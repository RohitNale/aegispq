# Generated from AegisPQ v0.1.0 release metadata.
# Source-based Rust derivation. For a nixpkgs PR, copy this file to
# pkgs/by-name/ae/aegispq/package.nix and Cargo.lock alongside it.
{
  lib,
  rustPlatform,
  fetchurl,
  pkg-config,
  clang,
  llvmPackages,
  alsa-lib,
  dbus,
  fontconfig,
  freetype,
  libGL,
  libxkbcommon,
  libxcb,
  wayland,
  wayland-protocols,
  vulkan-loader,
  vulkan-headers,
  xorg,
  xcb-util-cursor,
  xcb-util-image,
  xcb-util-keysyms,
  xcb-util-renderutil,
  xcb-util-wm,
}:

rustPlatform.buildRustPackage rec {
  pname = "aegispq";
  version = "0.1.0";

  src = fetchurl {
    url = "https://github.com/RohitNale/aegispq/archive/refs/tags/v${version}.tar.gz";
    hash = "sha256-T/sNs1JqjStV2jQcLHPDJt2hzi555rn0W4Q3LYjDbu0=";
  };

  cargoLock = {
    lockFile = ./Cargo.lock;
  };

  nativeBuildInputs = [
    pkg-config
    clang
    llvmPackages.libclang
    wayland-protocols
  ];

  buildInputs = [
    alsa-lib
    dbus
    fontconfig
    freetype
    libGL
    libxkbcommon
    libxcb
    vulkan-loader
    vulkan-headers
    wayland
    xcb-util-cursor
    xcb-util-image
    xcb-util-keysyms
    xcb-util-renderutil
    xcb-util-wm
    xorg.libX11
    xorg.libXcursor
    xorg.libXext
    xorg.libXfixes
    xorg.libXi
    xorg.libXrandr
    xorg.libXrender
  ];

  env.LIBCLANG_PATH = lib.makeLibraryPath [ llvmPackages.libclang.lib ];

  postInstall = ''
    install -Dm644 ${./io.github.RohitNale.AegisPQ.desktop} \
      "$out/share/applications/io.github.RohitNale.AegisPQ.desktop"
    install -Dm644 ${./io.github.RohitNale.AegisPQ.metainfo.xml} \
      "$out/share/metainfo/io.github.RohitNale.AegisPQ.metainfo.xml"
    install -Dm644 assets/logo.png \
      "$out/share/icons/hicolor/512x512/apps/io.github.RohitNale.AegisPQ.png"
  '';

  meta = {
    description = "Offline-first post-quantum SSH key auditor, hybrid key generator, SSH host manager, and encrypted secret vault.";
    homepage = "https://github.com/RohitNale/aegispq";
    downloadPage = "https://github.com/RohitNale/aegispq/releases";
    changelog = "https://github.com/RohitNale/aegispq/blob/main/CHANGELOG.md";
    license = lib.licenses.mit;
    mainProgram = "aegispq";
    platforms = [ "x86_64-linux" ];
  };
}
