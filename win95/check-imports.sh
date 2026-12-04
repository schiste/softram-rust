#!/bin/sh
# Fail if softram95.exe imports anything Windows 95 (retail, 1995) lacks,
# or if its PE header asks for a Windows newer than 4.0.
set -eu

EXE=${1:-build/softram95.exe}
OBJDUMP=${OBJDUMP:-i686-w64-mingw32-objdump}

# Every API softram95.c is allowed to use. All exist in Win95 RTM.
ALLOWED='KERNEL32.dll:ExitProcess
KERNEL32.dll:GetStdHandle
KERNEL32.dll:GetTickCount
KERNEL32.dll:GlobalMemoryStatus
KERNEL32.dll:lstrlenA
KERNEL32.dll:SetConsoleTitleA
KERNEL32.dll:Sleep
KERNEL32.dll:VirtualAlloc
KERNEL32.dll:WriteFile
USER32.dll:wsprintfA'

DUMP=$("$OBJDUMP" -p "$EXE")

# Import rows are "<vma> [<ordinal>] <hint> <name>"; older binutils omit the
# ordinal column, so take the name from the last field.
IMPORTS=$(printf '%s\n' "$DUMP" | awk '
    /DLL Name:/                        { dll = toupper($3); sub(/\.DLL$/, ".dll", dll); next }
    /^$/                               { dll = ""; next }
    dll && /^[ \t]+[0-9a-f]+[ \t]+/ && !/vma:/ { print dll ":" $NF }
' | sort -u)

# An empty list means the parser broke, not that the exe is clean.
if [ -z "$IMPORTS" ]; then
    echo "Could not read any imports from $EXE (objdump format changed?)"
    exit 1
fi

status=0
for imp in $IMPORTS; do
    if ! printf '%s\n' "$ALLOWED" | grep -qx "$imp"; then
        echo "NOT WIN95-SAFE: $imp"
        status=1
    fi
done

for field in MajorOSystemVersion MajorSubsystemVersion; do
    v=$(printf '%s\n' "$DUMP" | awk -v f="$field" '$1 == f { print $2 }')
    if [ "${v:-99}" -gt 4 ]; then
        echo "PE header $field is $v, Windows 95 needs <= 4"
        status=1
    fi
done

if [ $status -eq 0 ]; then
    echo "OK: $EXE imports:"
    printf '  %s\n' $IMPORTS
fi
exit $status
