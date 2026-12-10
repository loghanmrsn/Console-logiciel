#!/usr/bin/env bash
# Lanceur portable de Console CIEL pour Raspberry Pi OS 64 bits avec bureau.
set -eu

fail() {
    printf 'Console CIEL : %s\n' "$1" >&2
    exit 1
}

package_directory="$(CDPATH= cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)"
binary="$package_directory/console-ciel.arm64"

machine="$(uname -m)"
case "$machine" in
    aarch64|arm64) ;;
    *) fail "ce paquet nécessite Linux ARM64 (Raspberry Pi OS 64 bits), pas $machine." ;;
esac

if command -v getconf >/dev/null 2>&1; then
    user_bits="$(getconf LONG_BIT 2>/dev/null || true)"
    if [[ -n "$user_bits" && "$user_bits" != 64 ]]; then
        fail "le système utilisateur est en $user_bits bits ; Raspberry Pi OS 64 bits est nécessaire."
    fi
fi

[[ -f "$binary" && -r "$binary" ]] || fail "console-ciel.arm64 est absent ou illisible. Décompressez tout le ZIP."
if [[ ! -x "$binary" ]]; then
    chmod u+x -- "$binary" || fail "impossible de rendre console-ciel.arm64 exécutable dans ce dossier."
fi
[[ -x "$binary" ]] || fail "ce dossier ne permet pas l’exécution ; déplacez le paquet dans un dossier utilisateur exécutable."

if [[ -z "${DISPLAY:-}" && -z "${WAYLAND_DISPLAY:-}" ]]; then
    fail "ouvrez une session de bureau sur le Raspberry Pi, puis relancez ce script depuis un terminal de ce bureau."
fi

cd -- "$package_directory"
# An explicit trial lets Mesa choose the native driver in this desktop session.
case "${CIEL_GPU:-compatible}" in
    systeme)
        display_driver=x11
        if [[ -n "${WAYLAND_DISPLAY:-}" ]]; then display_driver=wayland; fi
        exec env -u LIBGL_ALWAYS_SOFTWARE -u GALLIUM_DRIVER -u DRI_PRIME \
            "$binary" --display-driver "$display_driver" --rendering-method gl_compatibility --rendering-driver opengl3_es "$@"
        ;;
    compatible) ;;
    *) fail "CIEL_GPU accepte compatible ou systeme." ;;
esac
if [[ -n "${DISPLAY:-}" ]]; then
    exec env -u DRI_PRIME LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=llvmpipe \
        "$binary" --display-driver x11 --rendering-method gl_compatibility --rendering-driver opengl3 "$@"
fi
exec "$binary" --rendering-method gl_compatibility --rendering-driver opengl3_es "$@"
