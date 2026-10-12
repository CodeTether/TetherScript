#!/usr/bin/env bash
# Real installed-binary sessions: navigation, prompt editing, confirmations, EOF.
set -euo pipefail
cd "$(dirname "$0")/.."
evidence="${1:?evidence directory required}"
for backend in vm interp; do
    root="$evidence/guided-$backend"
    mkdir -p "$root/folder"
    printf 'println("original")\n' > "$root/folder/hello.tether"
    printf '/home\nb\n1\n..\n1\n1\ne\n1\nprintln("guided-ok")\nq\ncancel\ns\nc\nr\nyes\nq\n' |
        tetherscript run "--$backend" --grant-fs "$root" examples/coding_tui.tether -- --no-gpu --plain > "$root/session.ansi" 2> "$root/session.stderr"
    test ! -s "$root/session.stderr"
    grep -q 'WELCOME' "$root/session.ansi"
    grep -q 'Line number>' "$root/session.ansi"
    grep -q 'Text for line 1>' "$root/session.ansi"
    grep -q 'Save / discard / cancel>' "$root/session.ansi"
    grep -q 'Run trusted code? yes / no>' "$root/session.ansi"
    grep -q 'run succeeded' "$root/session.ansi"
    grep -q 'Workbench closed.' "$root/session.ansi"
    test "$(cat "$root/folder/hello.tether")" = 'println("guided-ok")'
    printf '/home\nn\nunsaved.tether\ne\n1\nrecovery text\n' |
        tetherscript run "--$backend" --grant-fs "$root" examples/coding_tui.tether -- --no-gpu --plain > "$root/eof.ansi" 2> "$root/eof.stderr"
    test ! -s "$root/eof.stderr"
    test ! -e "$root/unsaved.tether"
    grep -q 'Input ended with UNSAVED buffer' "$root/eof.ansi"
    grep -q '"recovery text"' "$root/eof.ansi"
    printf '/home\nn\ncreated.tether\ne\n1\nprintln("created")\nq\nsave\n' |
        tetherscript run "--$backend" --grant-fs "$root" examples/coding_tui.tether -- --no-gpu --plain > "$root/new.ansi" 2> "$root/new.stderr"
    test ! -s "$root/new.stderr"
    test "$(cat "$root/created.tether")" = 'println("created")'
    grep -q 'Workbench closed.' "$root/new.ansi"
done
echo 'static/local: guided navigation/edit/save/run/quit/EOF sessions succeeded on both backends'