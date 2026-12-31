{
  description = "autocrank-evals — benchmark corpus and reproducible evaluation harness for autocrank";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    crane.url = "github:ipetkov/crane";
  };

  outputs = { self, nixpkgs, crane }:
    let
      version = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).package.version;
      systems = [ "x86_64-linux" "aarch64-linux" "aarch64-darwin" ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f system nixpkgs.legacyPackages.${system});

      mkRustSrc = pkgs:
        pkgs.lib.fileset.toSource {
          root = ./.;
          fileset = pkgs.lib.fileset.unions [
            ./Cargo.toml
            ./Cargo.lock
            ./clippy.toml
            ./manifest.lock.json
            ./src
            ./tests
            ./corpus
            ./eval_types
            ./suites
            (pkgs.lib.fileset.maybeMissing ./submissions)
          ];
        };

      mkCraneEnv = pkgs:
        let
          craneLib = crane.mkLib pkgs;
          rustSrc = mkRustSrc pkgs;
          commonArgs = {
            pname = "autocrank-evals";
            inherit version;
            src = rustSrc;
            strictDeps = true;
            nativeBuildInputs = [ pkgs.git ];
          };
          cargoArtifacts = craneLib.buildDepsOnly commonArgs;
          devCargoArtifacts = craneLib.buildDepsOnly (commonArgs // {
            pnameSuffix = "-dev-deps";
            CARGO_PROFILE = "";
          });
        in
        {
          inherit craneLib rustSrc commonArgs cargoArtifacts devCargoArtifacts;
        };

      mkMathPython = pkgs:
        pkgs.python3.withPackages (ps: [
          ps.sympy
          ps.numpy
          ps.scipy
          ps.mpmath
        ]);
    in
    {
      packages = forAllSystems (system: pkgs:
        let
          c = mkCraneEnv pkgs;
        in
        rec {
          autocrank-evals = c.craneLib.buildPackage (c.commonArgs // {
            inherit (c) cargoArtifacts;
            doCheck = false;
            meta = {
              description = "Benchmark corpus and reproducible evaluation harness for autocrank";
            };
          });
          default = autocrank-evals;
        });

      checks = forAllSystems (system: pkgs:
        let
          c = mkCraneEnv pkgs;
        in
        {
          autocrank-evals = self.packages.${system}.autocrank-evals;
          tests = c.craneLib.cargoTest (c.commonArgs // {
            cargoArtifacts = c.devCargoArtifacts;
            CARGO_PROFILE = "";
          });
          clippy = c.craneLib.cargoClippy (c.commonArgs // {
            inherit (c) cargoArtifacts;
            cargoClippyExtraArgs = "--all-targets -- -D warnings";
          });
          fmt = pkgs.runCommand "autocrank-evals-fmt-check" {
            nativeBuildInputs = [ pkgs.rustfmt ];
          } ''
            cd ${c.rustSrc}
            find src tests -name '*.rs' -exec rustfmt --edition 2024 --check {} +
            mkdir -p $out
          '';
        });

      apps = forAllSystems (system: _pkgs: {
        default = {
          type = "app";
          program = "${self.packages.${system}.default}/bin/autocrank-evals";
          meta = {
            description = "Benchmark corpus and reproducible evaluation harness for autocrank";
          };
        };
      });

      devShells = forAllSystems (system: pkgs:
        let
          isLinux = pkgs.stdenv.hostPlatform.isLinux;
          mkDevShell =
            if isLinux then
              pkgs.mkShell.override { stdenv = pkgs.stdenvAdapters.useMoldLinker pkgs.stdenv; }
            else
              pkgs.mkShell;
          linuxPkgs = pkgs.lib.optionals isLinux [ pkgs.mold pkgs.bubblewrap ];
          basePackages = [
            pkgs.cargo
            pkgs.rustc
            pkgs.rustfmt
            pkgs.clippy
            pkgs.git
            pkgs.sccache
            (mkMathPython pkgs)
          ] ++ linuxPkgs;
        in
        {
          default = mkDevShell {
            packages = basePackages;
            shellHook = ''
              if [ -t 1 ] && [ -t 2 ]; then
                echo "autocrank-evals shell ready (cargo + python3/sympy/numpy/scipy/mpmath + bwrap)" >&2
              fi
            '';
          };
          full = mkDevShell {
            packages = basePackages ++ [
              pkgs.pari
              pkgs.sage
              pkgs.lean4
            ];
            shellHook = ''
              if [ -t 1 ] && [ -t 2 ]; then
                echo "autocrank-evals full math shell ready (cargo + python3 + pari + sage + lean4 + bwrap)" >&2
              fi
            '';
          };
        });
    };
}
