{
  mkShell,
  toolchain,
  cargo-nextest,
  sccache,
  pkg-config,
  aws-lc,
  sqlite,
  mosquitto,
  nodejs,
  pnpm,
  formatter,
}:

mkShell {
  name = "afterimage";

  packages = [
    (toolchain.override {
      extensions = [
        "clippy"
        "rustfmt"
        "rust-src"
        "rust-analyzer"
      ];
    })
    cargo-nextest
    sccache
    sqlite
    # The broker the MQTT tests publish to.
    mosquitto
    nodejs
    pnpm
    formatter
  ];
  # The libraries the server links, found as its Nix build finds them.
  nativeBuildInputs = [ pkg-config ];
  buildInputs = [
    aws-lc
    sqlite
  ];

  env = {
    LIBSQLITE3_SYS_USE_PKG_CONFIG = "1";
    # A new checkout takes compiled dependencies from the ones before it. Each
    # version of sccache talks only to a server of its own, so it gets a socket of
    # its own.
    RUSTC_WRAPPER = "sccache";
    SCCACHE_CLIENT_SIDE = "1";
    SCCACHE_SERVER_UDS = "\\x00sccache-${sccache.version}";
  };
}
