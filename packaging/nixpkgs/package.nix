# ksic for nixpkgs: pkgs/by-name/ks/ksic/package.nix.
#
# The same package as the flake's, but from the release tarball so nix-update can
# bump it. `hash` and `cargoHash` are filled in by building once with lib.fakeHash
# and reading the value Nix prints.
{
  lib,
  rustPackages_1_100,
  fetchFromGitHub,
  makeWrapper,
  pkg-config,
  cmake,
  wayland-scanner,
  libxkbcommon,
  wayland,
  vulkan-loader,
  libGL,
  fontconfig,
  freetype,
  expat,
  alsa-lib,
  libx11,
  libxcursor,
  libxrandr,
  libxi,
  libxext,
  libxcb,
  sqlite,
  zlib,
}:

rustPackages_1_100.rustPlatform.buildRustPackage (finalAttrs: {
  pname = "ksic";
  version = "0.1.6-preview";

  src = fetchFromGitHub {
    owner = "quesadx";
    repo = "ksic-notes";
    tag = "v${finalAttrs.version}";
    hash = "sha256-ZO5S/5eGOXVrvkZrr94vjir0ZM73SBpOV6J61sVcG3k=";
  };

  cargoHash = "sha256-w0aUFoVOkBXUJyLaP+Ymp7zL21LJzjTW/oA2TI3V4f8=";
  cargoBuildFlags = [ "--package" "app-ui" ];

  # scripts/check.sh is the test gate: a Nix check would rebuild every test target
  # against a second profile.
  doCheck = false;

  nativeBuildInputs = [
    makeWrapper
    pkg-config
    cmake
    wayland-scanner
  ];

  # GPUI dlopens Vulkan, EGL and xkbcommon, so they are needed on the loader path
  # rather than linked. NixOS keeps the Mesa drivers outside the package.
  buildInputs = [
    libxkbcommon
    wayland
    vulkan-loader
    libGL
    fontconfig
    freetype
    expat
    alsa-lib
    libx11
    libxcursor
    libxrandr
    libxi
    libxext
    libxcb
    sqlite
    zlib
  ];

  postInstall = ''
    mv $out/bin/app-ui $out/bin/ksic
    install -Dm644 resources/ksic.desktop $out/share/applications/io.github.quesadx.ksic.desktop
    install -Dm644 resources/branding/ksic/app/vector/ksic_app.svg $out/share/icons/hicolor/scalable/apps/io.github.quesadx.ksic.svg
    install -Dm644 resources/io.github.quesadx.ksic.metainfo.xml $out/share/metainfo/io.github.quesadx.ksic.metainfo.xml

    # One glibc malloc arena: per-thread arenas each kept a peak copy of background
    # loads (D-0056).
    wrapProgram $out/bin/ksic \
      --set-default MALLOC_ARENA_MAX 1 \
      --prefix LD_LIBRARY_PATH : ${lib.makeLibraryPath finalAttrs.buildInputs} \
      --run '
        if [ -d /run/opengl-driver/lib ]; then
          export LD_LIBRARY_PATH="/run/opengl-driver/lib''${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
          export LIBGL_DRIVERS_PATH="/run/opengl-driver/lib/dri''${LIBGL_DRIVERS_PATH:+:$LIBGL_DRIVERS_PATH}"
          if [ -z "''${VK_ICD_FILENAMES:-}" ]; then
            export VK_ICD_FILENAMES="$(ls /run/opengl-driver/share/vulkan/icd.d/*.json 2>/dev/null | paste -sd: -)"
          fi
        fi
      '
  '';

  meta = {
    description = "Local-first Markdown notes, calendar, tasks and projects";
    homepage = "https://github.com/quesadx/ksic-notes";
    license = lib.licenses.mit;
    mainProgram = "ksic";
    platforms = lib.platforms.linux;
    sourceProvenance = [ lib.sourceTypes.fromSource ];
    # PR: add `quesadx` to maintainers/maintainer-list.nix and list it here.
    maintainers = [ ];
  };
})
