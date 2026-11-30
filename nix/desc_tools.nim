## R2's Nim side (stepSDK-plan §6.4), compiled inside core's own `lcn-gen` derivation at the
## pinned revision, as R1's `cbor_verdicts.nim` is; nothing in core changes.
##
## - `headers DESC OUTDIR` writes the contract header the description describes, byte for byte
##   what `lcn-gen types` writes (`renderTypesHeader`): the C side of the layout probe.
## - `binding DESC` prints the binding's module name, its symbol prefix, its call-surface
##   descriptor in hex and the name of its `_MODULE_async_api`, `-` for one it lacks.
## - `verdicts INPUTS` validates each input against a declaration with the kit's own validator:
##   `validatePath` over `planned(schemaSetFor(model, ctx))` per document, as
##   `iface/payload.nim` builds its sets, in the marked scope when asked (G278).
##
## Usage: desc_tools headers DESC OUTDIR
##        desc_tools binding DESC
##        desc_tools verdicts INPUTS > VERDICTS
## An INPUTS line is `<description file> <declaration> <m|u> <hex>`; a verdict line is `ok`,
## `err <hex of the path, a CBOR array>`, or `malformed`.

import std/[os, strutils, tables]
import results
import logos_sdk_common/base/wipe
import logos_sdk_common/cbor/[decode, encode, value]
import logos_sdk_common/codegen/[describe, describeh]
import logos_sdk_common/commitment/[choice, construct, schema]
import logos_sdk_common/crypto/blake3
import logos_sdk_common/iface/[accept, surface]

proc bytesOf(s: string): seq[byte] =
  result = newSeq[byte](s.len)
  for i, c in s:
    result[i] = byte(c)

proc hexOf(data: openArray[byte]): string =
  result = newStringOfCap(data.len * 2)
  for b in data:
    result.add(toLowerAscii(toHex(b)))

proc unhex(h: string): seq[byte] =
  result = newSeq[byte](h.len div 2)
  for i in 0 ..< result.len:
    result[i] = byte(parseHexInt(h[2 * i .. 2 * i + 1]))

type Loaded = object
  models: seq[SchemaModel]
  sets: seq[PlannedSet]

proc load(path: string): Loaded =
  let (d, _) = readDescription(bytesOf(readFile(path))).valueOr:
    quit(path & ": " & error, 1)
  var ctx: SchemaContext
  if d.module.isSome:
    let b = d.binding.valueOr:
      quit(path & ": " & error, 1)
    ctx = b.context
  elif not d.common:
    let s = d.contractSet.valueOr:
      quit(path & ": " & error, 1)
    ctx = s.context
  for c in d.documents:
    result.models.add(c.model)
    result.sets.add(planned(schemaSetFor(c.model, ctx)))

proc verdict(l: Loaded, name: string, marked: bool, data: seq[byte]): string =
  var opts = defaultDecodeOptions()
  opts.allowInvalidUtf8 = true
  let v = decodeCbor(data, opts).valueOr:
    return "malformed"
  for i, m in l.models:
    let decl = m.find(name)
    if decl.isSome:
      var r: Result[void, seq[CborValue]]
      markedScope(marked):
        r = l.sets[i].validatePath(0, decl.get.body, v)
      if r.isOk:
        return "ok"
      return "err " & hexOf(encodeCbor(cborArray(r.error)))
  quit("no declaration " & name, 1)

proc main() =
  if paramCount() == 3 and paramStr(1) == "headers":
    let desc = paramStr(2)
    let v = decodeCbor(bytesOf(readFile(desc))).valueOr:
      quit(desc & ": " & $error, 1)
    let h = renderTypesHeader(v).valueOr:
      quit(desc & ": " & error, 1)
    let stem = v.lookup("c").get.lookup("stem").get.text
    writeFile(paramStr(3) / stem & "_types.h", h)
  elif paramCount() == 2 and paramStr(1) == "binding":
    # The binding's module name and call-surface descriptor, as the description carries them.
    let desc = paramStr(2)
    let v = decodeCbor(bytesOf(readFile(desc))).valueOr:
      quit(desc & ": " & $error, 1)
    let b = v.lookup("binding").get
    echo "module ", b.lookup("module").get.text
    echo "prefix logos_", b.lookup("module_c").get.text
    let s = b.lookup("call_surface")
    echo "surface ", (if s.isSome: hexOf(s.get.bytes) else: "-")
    # `_MODULE_async_api`, which the format names apart from `exports`: the SDK's choice.
    let a = b.lookup("async_api")
    echo "async ", (if a.isSome: a.get.text else: "-")
  elif paramCount() == 2 and paramStr(1) == "contracts":
    let p = paramStr(2)
    if p.endsWith(".lcnbd"):
      let (d, _) = readDescription(bytesOf(readFile(p))).valueOr:
        quit(p & ": " & error, 1)
      if d.primary.isSome:
        echo "primary ", hexOf(d.primary.get.root)
      for iface in d.interfaces:
        echo "implements ", hexOf(iface.root)
    else:
      let s = acceptContractSet(readFile(p)).valueOr:
        quit(p & ": " & $error, 1)
      echo "primary ", hexOf(s.primary.root)
  elif paramCount() == 2 and paramStr(1) == "schema":
    let (d, _) = readDescription(bytesOf(readFile(paramStr(2)))).valueOr:
      quit(paramStr(2) & ": " & error, 1)
    let b = d.binding.valueOr:
      quit(paramStr(2) & ": " & error, 1)
    let root = b.primary.get.root
    let resp = schemaResponse(b, root).valueOr:
      quit(paramStr(2) & ": " & error, 1)
    echo hexOf(encodeCbor(resp))
  elif paramCount() == 2 and paramStr(1) == "blake3":
    var h: Blake3Hasher
    h.init()
    let data = readFile(paramStr(2))
    h.update(data.toOpenArrayByte(0, data.high))
    echo hexOf(h.finish())
  elif paramCount() == 2 and paramStr(1) == "verdicts":
    var loaded = initTable[string, Loaded]()
    var output = newStringOfCap(1 shl 20)
    for line in lines(paramStr(2)):
      let f = line.splitWhitespace()
      if f.len != 4:
        quit("a malformed input line: " & line, 1)
      if f[0] notin loaded:
        loaded[f[0]] = load(f[0])
      output.add(verdict(loaded[f[0]], f[1], f[2] == "m", unhex(f[3])))
      output.add('\n')
    stdout.write(output)
  else:
    quit("usage: desc_tools headers DESC OUTDIR | binding DESC | verdicts INPUTS", 2)

main()
