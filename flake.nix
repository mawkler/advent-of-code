{
  description = "Advent of Code solutions";

  inputs.nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";

  outputs =
    { nixpkgs, ... }:
    let
      forAllSystems = nixpkgs.lib.genAttrs [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];
    in
    {
      devShells = forAllSystems (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
        in
        {
          default = pkgs.mkShell {
            packages = with pkgs; [
              cargo
              rustc
              clippy
              rustfmt
              rust-analyzer
            ];
            RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
            # rust-analyzer runs cargo through rustup's proxy (~/.cargo/bin/cargo) when it exists,
            # pointed at rustc's sysroot, which has no cargo in nixpkgs. It keeps this value instead.
            RUSTUP_TOOLCHAIN = pkgs.symlinkJoin {
              name = "rust-toolchain";
              paths = with pkgs; [
                cargo
                rustc
                clippy
                rustfmt
                rust-analyzer
              ];
            };
          };
        }
      );
    };
}
