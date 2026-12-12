{
  description = "hollowOS dev shell";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { nixpkgs, rust-overlay, ... }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs {
        inherit system;
        overlays = [ rust-overlay.overlays.default ];
      };
      rust = pkgs.rust-bin.selectLatestNightlyWith (toolchain:
        toolchain.default.override {
          extensions = [ "rust-src" "llvm-tools-preview" "rust-analyzer" ];
          targets = [ "x86_64-unknown-none" ];
        });
    in {
      devShells.${system}.default = pkgs.mkShell {
        packages = [ rust pkgs.qemu ];
        shellHook = ''export PATH="$HOME/.cargo/bin:$PATH"'';
      };
    };
}
