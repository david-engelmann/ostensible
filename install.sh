#!/bin/sh
# Checksum-verifying installer for ostensible prebuilt release archives.
set -eu

REPO="david-engelmann/ostensible"
BIN="ostensible"
DEFAULT_INSTALL_DIR="${HOME:-}/.local/bin"
INSTALL_DIR="${OSTENSIBLE_INSTALL_DIR:-$DEFAULT_INSTALL_DIR}"
VERSION="${OSTENSIBLE_VERSION:-latest}"
EXPLICIT_INSTALL_DIR="${OSTENSIBLE_INSTALL_DIR:-}"

usage() {
    cat <<'EOF'
Usage: install.sh [--bin-dir DIR] [--version TAG] [-h|--help]

Installs the SHA-256 verified prebuilt ostensible release binary.
Environment variables OSTENSIBLE_INSTALL_DIR and OSTENSIBLE_VERSION remain supported.
EOF
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --bin-dir)
            if [ "$#" -lt 2 ] || [ -z "$2" ]; then
                echo "ostensible install error, --bin-dir requires a directory argument" >&2
                exit 2
            fi
            INSTALL_DIR="$2"
            EXPLICIT_INSTALL_DIR="$2"
            shift 2
            ;;
        --bin-dir=*)
            INSTALL_DIR="${1#*=}"
            EXPLICIT_INSTALL_DIR="$INSTALL_DIR"
            if [ -z "$INSTALL_DIR" ]; then
                echo "ostensible install error, --bin-dir requires a non-empty directory argument" >&2
                exit 2
            fi
            shift
            ;;
        --version)
            if [ "$#" -lt 2 ] || [ -z "$2" ]; then
                echo "ostensible install error, --version requires a tag argument" >&2
                exit 2
            fi
            VERSION="$2"
            shift 2
            ;;
        --version=*)
            VERSION="${1#*=}"
            if [ -z "$VERSION" ]; then
                echo "ostensible install error, --version requires a non-empty tag argument" >&2
                exit 2
            fi
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            echo "ostensible install error, unknown argument '$1'" >&2
            usage >&2
            exit 2
            ;;
    esac
done

if [ -z "$EXPLICIT_INSTALL_DIR" ] && [ -z "${HOME:-}" ]; then
    echo "ostensible install error, HOME is not set so pass --bin-dir or OSTENSIBLE_INSTALL_DIR explicitly" >&2
    exit 1
fi

need_cmd() {
    if ! command -v "$1" >/dev/null 2>&1; then
        echo "ostensible install error, required command '$1' not found" >&2
        exit 1
    fi
}

need_cmd curl
need_cmd tar
need_cmd uname
need_cmd mktemp
need_cmd awk
need_cmd sed
need_cmd head
need_cmd tr

OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
    Linux) OS_PART="unknown-linux-musl" ;;
    Darwin) OS_PART="apple-darwin" ;;
    *)
        echo "ostensible install error, unsupported operating system '$OS' (use Cargo or Windows zip release)" >&2
        exit 1
        ;;
esac

case "$ARCH" in
    x86_64|amd64) ARCH_PART="x86_64" ;;
    aarch64|arm64) ARCH_PART="aarch64" ;;
    *)
        echo "ostensible install error, unsupported architecture '$ARCH'" >&2
        exit 1
        ;;
esac

TARGET="${ARCH_PART}-${OS_PART}"

parse_tag() {
    tr ',' '\n' | sed -n 's/.*"tag_name"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' | head -n 1
}

if [ "$VERSION" = "latest" ]; then
    API_URL="${OSTENSIBLE_RELEASES_API:-https://api.github.com/repos/${REPO}/releases/latest}"
    TAG=""
    AUTH_TOKEN="${GITHUB_TOKEN:-${GH_TOKEN:-}}"
    case "$API_URL" in
        https://api.github.com/*)
            if [ -n "$AUTH_TOKEN" ]; then
                TAG="$(curl -fsSL -H "Authorization: Bearer ${AUTH_TOKEN}" "$API_URL" 2>/dev/null | parse_tag || true)"
            fi
            ;;
    esac
    if [ -z "$TAG" ]; then
        TAG="$(curl -fsSL "$API_URL" | parse_tag)"
    fi
    if [ -z "$TAG" ]; then
        echo "ostensible install error, could not resolve latest release tag from $API_URL" >&2
        exit 1
    fi
else
    case "$VERSION" in
        v*) TAG="$VERSION" ;;
        *) TAG="v$VERSION" ;;
    esac
fi

case "$TAG" in
    ''|*[!A-Za-z0-9._+-]*)
        echo "ostensible install error, invalid release tag '$TAG'" >&2
        exit 1
        ;;
esac

ARCHIVE="${BIN}-${TAG}-${TARGET}.tar.gz"
BASE_URL="${OSTENSIBLE_RELEASE_BASE_URL:-https://github.com/${REPO}/releases/download/${TAG}}"

TMP_DIR="$(mktemp -d)"
STAGE_BIN=""
cleanup() {
    rm -rf "$TMP_DIR"
    if [ -n "$STAGE_BIN" ] && [ -f "$STAGE_BIN" ]; then
        rm -f "$STAGE_BIN"
    fi
}
trap cleanup EXIT INT TERM

if ! curl -fsSL "${BASE_URL}/${ARCHIVE}" -o "${TMP_DIR}/${ARCHIVE}"; then
    echo "ostensible install error, prebuilt archive ${ARCHIVE} is not available at ${BASE_URL} (build from source with cargo install --git https://github.com/${REPO} --locked)" >&2
    exit 1
fi

if ! curl -fsSL "${BASE_URL}/${ARCHIVE}.sha256" -o "${TMP_DIR}/${ARCHIVE}.sha256"; then
    echo "ostensible install error, checksum file ${ARCHIVE}.sha256 is not available at ${BASE_URL}" >&2
    exit 1
fi

EXPECTED="$(awk '{print $1}' "${TMP_DIR}/${ARCHIVE}.sha256")"
if [ -z "$EXPECTED" ]; then
    echo "ostensible install error, checksum file ${ARCHIVE}.sha256 is empty" >&2
    exit 1
fi

if command -v sha256sum >/dev/null 2>&1; then
    ACTUAL="$(sha256sum "${TMP_DIR}/${ARCHIVE}" | awk '{print $1}')"
elif command -v shasum >/dev/null 2>&1; then
    ACTUAL="$(shasum -a 256 "${TMP_DIR}/${ARCHIVE}" | awk '{print $1}')"
else
    echo "ostensible install error, neither sha256sum nor shasum is available to verify ${ARCHIVE}" >&2
    exit 1
fi

if [ "$EXPECTED" != "$ACTUAL" ]; then
    echo "ostensible install error, SHA-256 mismatch for ${ARCHIVE} (expected ${EXPECTED}, got ${ACTUAL})" >&2
    exit 1
fi

tar -xzf "${TMP_DIR}/${ARCHIVE}" -C "$TMP_DIR"
mkdir -p "$INSTALL_DIR"
STAGE_BIN="${INSTALL_DIR}/.${BIN}.tmp.$$"
cp "${TMP_DIR}/${BIN}" "$STAGE_BIN"
chmod 0755 "$STAGE_BIN"
mv -f "$STAGE_BIN" "${INSTALL_DIR}/${BIN}"
STAGE_BIN=""

echo "installed ${BIN} (${TAG}, ${TARGET}) to ${INSTALL_DIR}/${BIN}"
