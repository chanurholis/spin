{
  lib,
  rustPlatform,
  pkg-config,
  wrapGAppsHook3,
  stdenv,
  nasm,

  alsa-lib,
  dbus,
  fontconfig,
  glib-networking,
  gsettings-desktop-schemas,
  gst_all_1,
  gtk3,
  libGL,
  libx11,
  libxkbcommon,
  libxcursor,
  libxi,
  libxrandr,
  openssl,
  sqlite,
  pulseaudio,
  vulkan-loader,
  wayland,
  webkitgtk_4_1,
}:
let
  cargoToml = fromTOML (builtins.readFile ../Cargo.toml);
  version = cargoToml.package.version;

  inherit (stdenv.hostPlatform) isx86_64;
in
rustPlatform.buildRustPackage {
  pname = "ytm-rs";
  inherit version;
  src = ./..;
  cargoLock.lockFile = ../Cargo.lock;

  nativeBuildInputs = [
    pkg-config
    wrapGAppsHook3
  ]
  ++ lib.optionals isx86_64 [
    nasm
  ];

  buildInputs = [
    alsa-lib
    dbus
    fontconfig
    glib-networking
    gsettings-desktop-schemas
    # WebKitGTK plays sound through GStreamer; wrapGAppsHook3 puts these plugins on its
    # path. Without the good ones, sign-in freezes at Google's captcha (#625).
    gst_all_1.gst-plugins-base
    gst_all_1.gst-plugins-good
    gtk3
    libGL
    libx11
    libxkbcommon
    libxcursor
    libxi
    libxrandr
    openssl
    # The sandboxed build links the system SQLite, not the copy rusqlite bundles.
    sqlite
    vulkan-loader
    wayland
    webkitgtk_4_1
  ];

  # The app loads these at run time rather than linking them. wrapGAppsHook3 builds the
  # wrapper from gappsWrapperArgs only (makeWrapperArgs isn't read for a Rust package).
  preFixup = ''
    gappsWrapperArgs+=(
      --prefix LD_LIBRARY_PATH : "${
        lib.makeLibraryPath [
          libGL
          libx11
          libxkbcommon
          libxcursor
          libxi
          libxrandr
          vulkan-loader
          wayland
        ]
      }"
      # Recognize song records with parec: the system's first, if it has one.
      --suffix PATH : "${lib.makeBinPath [ pulseaudio ]}"
    )
  '';

  # nixpkgs' OpenSSL, not the copy the other Linux builds compile in (Cargo.toml).
  env.OPENSSL_NO_VENDOR = "1";

  # The build sandbox resolves "localhost" but not "LocalHost." (a trailing dot), which
  # this test looks up; it passes everywhere else, so it's left out here.
  checkFlags = [ "--skip" "the_proxys_own_name_may_lead_home" ];

  postInstall = ''
    install -Dm644 linux/ytm-rs.desktop $out/share/applications/ytm-rs.desktop
    install -Dm644 assets/icon/icon.png $out/share/icons/hicolor/256x256/apps/ytm-rs.png
    install -Dm644 LICENSE $out/share/licenses/ytm-rs/LICENSE
  '';

  meta = {
    description = "Spin, a native YouTube Music client";
    homepage = "https://github.com/chanurholis/spin";
    license = lib.licenses.gpl3Only;
    mainProgram = "ytm-rs";
    platforms = lib.platforms.linux;
  };
}
