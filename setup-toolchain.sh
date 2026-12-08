#!/usr/bin/env bash
set -euo pipefail

RUST_VERSION="1.100.1"
HOST_TRIPLE="x86_64-unknown-linux-gnu"
DIST_URL="https://static.rust-lang.org/dist/rust-${RUST_VERSION}-${HOST_TRIPLE}.tar.xz"

REPO_ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)"
TOOLCHAIN_DIR="${REPO_ROOT}/toolchain"
BIN_DIR="${REPO_ROOT}/bin"

MODE="auto"
WITH_DOCS=0
FORCE=0

usage() {
    cat <<EOF
Usage: $(basename "$0") [OPTIONS]

Populate the portable Rust ${RUST_VERSION} toolchain in ./toolchain and create
relative symlinks in ./bin and ./lib.

Options:
  --from-rustup   Copy from local \$RUSTUP_HOME/toolchains/stable-${HOST_TRIPLE}
  --download      Download official standalone tarball from static.rust-lang.org
  --links-only    Only create/refresh ./bin and ./lib symlinks
  --with-docs     Include share/doc (~929 MB on disk; omitted by default)
  --force         Re-populate ./toolchain even if it already exists
  -h, --help      Show this help message
EOF
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --from-rustup) MODE="rustup" ;;
        --download)    MODE="download" ;;
        --links-only)  MODE="links" ;;
        --with-docs)   WITH_DOCS=1 ;;
        --force)       FORCE=1 ;;
        -h|--help)     usage; exit 0 ;;
        *)
            echo "Unknown option: $1" >&2
            usage >&2
            exit 1
            ;;
    esac
    shift
done

create_links() {
    if [ ! -d "${TOOLCHAIN_DIR}/bin" ] || [ ! -d "${TOOLCHAIN_DIR}/lib" ]; then
        echo "Error: ${TOOLCHAIN_DIR}/bin or ${TOOLCHAIN_DIR}/lib not found." >&2
        exit 1
    fi

    mkdir -p "${BIN_DIR}"
    local tool name
    for tool in "${TOOLCHAIN_DIR}/bin/"*; do
        [ -e "$tool" ] || continue
        name="$(basename -- "$tool")"
        ln -sfn "../toolchain/bin/${name}" "${BIN_DIR}/${name}"
    done
    ln -sfn "toolchain/lib" "${REPO_ROOT}/lib"
}

copy_from_rustup() {
    local rustup_home="${RUSTUP_HOME:-${HOME}/.rustup}"
    local src="${rustup_home}/toolchains/stable-${HOST_TRIPLE}"

    if [ ! -x "${src}/bin/rustc" ]; then
        return 1
    fi

    if ! "${src}/bin/rustc" --version | grep -q "${RUST_VERSION}"; then
        echo "Note: local rustup toolchain at ${src} is not ${RUST_VERSION}; skipping." >&2
        return 1
    fi

    echo "Copying portable toolchain (${RUST_VERSION}) from ${src}..."
    rm -rf "${TOOLCHAIN_DIR}"
    mkdir -p "${TOOLCHAIN_DIR}/share"
    cp -a "${src}/bin" "${src}/lib" "${src}/libexec" "${src}/etc" "${TOOLCHAIN_DIR}/"
    for sub in man zsh; do
        if [ -d "${src}/share/${sub}" ]; then
            cp -a "${src}/share/${sub}" "${TOOLCHAIN_DIR}/share/"
        fi
    done
    if [ "${WITH_DOCS}" -eq 1 ] && [ -d "${src}/share/doc" ]; then
        cp -a "${src}/share/doc" "${TOOLCHAIN_DIR}/share/"
    fi
    return 0
}

install_from_dist() {
    local tmpdir tarball extract_dir
    tmpdir="$(mktemp -d)"
    trap 'rm -rf "${tmpdir:-}"' EXIT

    tarball="${tmpdir}/rust-${RUST_VERSION}-${HOST_TRIPLE}.tar.xz"
    echo "Downloading ${DIST_URL}..."
    curl -fL --progress-bar "${DIST_URL}" -o "${tarball}"

    echo "Extracting toolchain archive..."
    tar -xf "${tarball}" -C "${tmpdir}"
    extract_dir="${tmpdir}/rust-${RUST_VERSION}-${HOST_TRIPLE}"

    rm -rf "${TOOLCHAIN_DIR}"
    mkdir -p "${TOOLCHAIN_DIR}"

    local args=("--prefix=${TOOLCHAIN_DIR}" "--disable-ldconfig")
    if [ "${WITH_DOCS}" -eq 0 ]; then
        args+=("--without=rust-docs")
    fi

    echo "Installing portable toolchain into ${TOOLCHAIN_DIR}..."
    "${extract_dir}/install.sh" "${args[@]}"
}

if [ "${MODE}" = "links" ]; then
    create_links
    echo "Refreshed symlinks in ${BIN_DIR} and ${REPO_ROOT}/lib."
    exit 0
fi

if [ "${FORCE}" -eq 0 ] && [ -x "${TOOLCHAIN_DIR}/bin/rustc" ]; then
    echo "Toolchain already present at ${TOOLCHAIN_DIR}; refreshing symlinks."
    create_links
    exit 0
fi

case "${MODE}" in
    rustup)
        if ! copy_from_rustup; then
            echo "Error: matching Rust ${RUST_VERSION} toolchain not found in \${RUSTUP_HOME:-~/.rustup}." >&2
            exit 1
        fi
        ;;
    download)
        install_from_dist
        ;;
    auto)
        if ! copy_from_rustup; then
            install_from_dist
        fi
        ;;
esac

create_links
echo "Done. Load with '. ./env.sh' or run './bin/cargo test'."
