#!/bin/sh
# Portable Rust toolchain environment setup for this repository.
# Source this file in your shell:
#   . ./env.sh

if [ -n "${BASH_SOURCE:-}" ]; then
    _rust_course_script="${BASH_SOURCE}"
elif [ -n "${ZSH_VERSION:-}" ]; then
    eval '_rust_course_script="${(%):-%x}"'
elif [ -n "${0:-}" ] && [ -f "$0" ] && [ "$(basename -- "$0")" = "env.sh" ]; then
    _rust_course_script="$0"
elif [ -f "$PWD/env.sh" ] && [ -d "$PWD/toolchain/bin" ]; then
    _rust_course_script="$PWD/env.sh"
else
    printf '%s\n' "Error: cannot determine repository root; source env.sh from the repo root or use bash/zsh." >&2
    return 1 2>/dev/null || exit 1
fi

RUST_COURSE_ROOT="$(CDPATH='' cd -- "$(dirname -- "$_rust_course_script")" && pwd -P)"
export RUST_COURSE_ROOT

case ":${PATH}:" in
    *:"$RUST_COURSE_ROOT/bin":*)
        ;;
    *)
        export PATH="$RUST_COURSE_ROOT/bin:$PATH"
        ;;
esac

unset _rust_course_script

