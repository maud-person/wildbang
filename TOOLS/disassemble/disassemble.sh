#!/bin/sh
# Show a kernel as its chip runs it: the instructions the 5800 is given, read back from the bytes our compiler
# wrote.
#
#   disassemble.sh 5800 [wildbang arguments]      the program as an argument, or on standard input
#
# The card's kernel is WGSL, compiled by its driver through wgpu, and what the driver makes of it is not to be had
# that way: `wildbang --kernel --device 3080` prints the WGSL.
set -eu

[ $# -ge 1 ] || { echo "usage: $0 5800 [wildbang arguments]" >&2; exit 2; }
device=$1
shift
root=$(cd "$(dirname "$0")/../.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

case $device in
5800)
    cd "$root"
    cargo run -q -- --kernel --device 5800 "$@" > "$work/kernel"
    # The kernel is printed as bytes in hexadecimal. After its `ret` come its constants, which are not code.
    xxd -r -p "$work/kernel" > "$work/kernel.bin"
    objdump -D -b binary -mi386:x86-64 -M intel "$work/kernel.bin" |
        awk -F'\t' '/^ +[0-9a-f]+:/ && NF >= 3 { print "  " $3; n++; if ($3 ~ /^ret/) exit }
                    END { print n " instructions" }'
    ;;
3080)
    echo "$0: the card's kernel is WGSL, and its driver's instructions are not to be had through wgpu;" >&2
    echo "  wildbang --kernel --device 3080 prints the WGSL" >&2
    exit 2
    ;;
*)
    echo "$0: the device is 5800, not $device" >&2
    exit 2
    ;;
esac
