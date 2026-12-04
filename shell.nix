let
  rustOverlay = builtins.fetchTarball "https://github.com/oxalica/rust-overlay/archive/master.tar.gz";
  pkgs = import <nixpkgs> { overlays = [ (import rustOverlay) ]; };
  
  # Select a specific version, e.g., "1.70.0" or use "latest"
  rustVersion = "latest";
  rust = pkgs.rust-bin.stable.${rustVersion}.default.override {
    extensions = [ "rust-src" "rust-analyzer" ];
  };
in

pkgs.mkShell {
  buildInputs = [
    pkgs.postgresql
    rust
    pkgs.pkg-config
    pkgs.openssl
    # Add other dependencies like openssl, glib, etc. here
  ];

  RUST_BACKTRACE = 1;

  RUST_SRC_PATH = "~/Documents/rust-projects/aoc-2026";
}   

