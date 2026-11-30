## The Nim kit's side of R1's differential run (stepSDK-plan §3.6): each input line, hex, through
## the kit's own decoder at core `ce16e2e` under three option sets, strict, payload (invalid UTF-8
## kept) and the depth floor (128), with one verdict each: `ok <hex of encodeCbor>` or the
## decoder's error text. Compiled inside core's own `lcn-gen` derivation (as spike 2 was), so it
## uses the kit's pinned compiler and dependencies; nothing in core changes.
##
## Usage: cbor_verdicts INPUTS > VERDICTS

import std/[os, strutils]
import results
import logos_sdk_common/cbor/[decode, encode]

proc hexOf(data: openArray[byte]): string =
  result = newStringOfCap(data.len * 2)
  for b in data:
    result.add(toLowerAscii(toHex(b)))

proc verdict(data: seq[byte], opts: DecodeOptions): string =
  let r = decodeCbor(data, opts)
  if r.isOk:
    "ok " & hexOf(encodeCbor(r.get))
  else:
    $r.error

proc main() =
  if paramCount() != 1:
    quit("usage: cbor_verdicts INPUTS", 2)
  var strict = defaultDecodeOptions()
  var payload = defaultDecodeOptions()
  payload.allowInvalidUtf8 = true
  var floor = defaultDecodeOptions()
  floor.maxDepth = MinMaxDepth
  var output = newStringOfCap(1 shl 20)
  for line in lines(paramStr(1)):
    let h = line.strip()
    var data = newSeq[byte](h.len div 2)
    for i in 0 ..< data.len:
      data[i] = byte(parseHexInt(h[2 * i .. 2 * i + 1]))
    output.add(verdict(data, strict))
    output.add(" | ")
    output.add(verdict(data, payload))
    output.add(" | ")
    output.add(verdict(data, floor))
    output.add('\n')
    if output.len > (1 shl 20):
      stdout.write(output)
      output.setLen(0)
  stdout.write(output)

main()
