{
  description = "Advent of Code in Rust";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux"; # use "aarch64-linux" on ARM
      pkgs = nixpkgs.legacyPackages.${system};
    in {
      devShells.${system}.default = pkgs.mkShell {
        packages = with pkgs; [
	  git
	  neovim
          cargo
          rustc
          rustfmt
          clippy
          rust-analyzer
        ];
        # lets rust-analyzer find the standard library's source
        RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
      };
    };
}
