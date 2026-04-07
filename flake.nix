{
  description = "nia-memo - A simple text editor built with egui";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixpkgs-unstable";
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    { self, ... }@inputs:
    let
      system = "x86_64-linux";
      pkgs = import inputs.nixpkgs { inherit system; };
      fenixPkgs = inputs.fenix.packages.${system};
      rustToolchain = fenixPkgs.combine [
        fenixPkgs.stable.rustc
        fenixPkgs.stable.cargo
        fenixPkgs.stable.clippy
        fenixPkgs.stable.rustfmt
        fenixPkgs.stable.rust-src
        fenixPkgs.targets.x86_64-pc-windows-gnu.stable.rust-std
      ];
    in
    {
      devShells.${system}.default = pkgs.mkShell {
        packages = [
          rustToolchain
          pkgs.zig
          pkgs.cargo-zigbuild
          pkgs.rust-analyzer
        ];

        env = {
          RUST_SRC_PATH = "${rustToolchain}/lib/rustlib/src/rust/library";
        };
      };
    };
}
