{
  description = "windowsill: declare your Windows setup";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { nixpkgs, fenix, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      f = fenix.packages.${system};

      # Stable Rust for Linux, plus the standard library for the Windows target
      toolchain = f.combine [
        f.stable.cargo
        f.stable.rustc
        f.stable.clippy
        f.stable.rustfmt
        f.stable.rust-src
        f.stable.rust-analyzer
        f.targets.x86_64-pc-windows-gnu.stable.rust-std
      ];

      # MinGW cross compiler, used as the linker for the Windows exe
      mingw = pkgs.pkgsCross.mingw-msvcrt-x86_64;
    in
    {
      devShells.${system}.default = pkgs.mkShell {
        name = "sill";
        packages = [
          toolchain
          mingw.stdenv.cc
        ];

        CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = "${mingw.stdenv.cc}/bin/${mingw.stdenv.cc.targetPrefix}cc";
        CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS = "-L native=${mingw.windows.pthreads}/lib";
      };
    };
}
