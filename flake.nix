{
    description = "Rust tools for the TI-84 Plus CE graphing calculator";
    inputs = {
        nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
        flake-utils.url = "github:numtide/flake-utils";
        rust-overlay = {
            url = "github:oxalica/rust-overlay";
            inputs.nixpkgs.follows = "nixpkgs";
        };
    };
    outputs = {
        self,
        nixpkgs,
        flake-utils,
        rust-overlay,
        ...
    }:
        flake-utils.lib.eachDefaultSystem (system: let
            inherit (nixpkgs) lib;
            pkgs = import nixpkgs {
                localSystem.system = system;
                overlays = [(import rust-overlay)];
            };
            rust = pkgs.rust-bin.selectLatestNightlyWith (toolchain: toolchain.default);
            rustPlatform = pkgs.makeRustPlatform {
                cargo = rust;
                rustc = rust;
            };
        in {
            formatter = pkgs.alejandra;
            devShells.default = pkgs.mkShell {
                packages = with pkgs; [
                    (rust-bin.selectLatestNightlyWith (toolchain:
                        toolchain.default.override {
                            extensions = [
                                # For debug purposes
                                "rust-analyzer"
                                "rust-src"
                            ];
                        }))
                ];
            };
        });
}
