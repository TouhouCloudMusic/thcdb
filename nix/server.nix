{
  pkgs,
  crane,
  rust-overlay,
}:
let
  rust = rust-overlay.lib.mkRustBin { } pkgs;
  toolchain = rust.selectLatestNightlyWith (
    nightly:
    nightly.minimal.override {
      extensions = [
        "rustfmt"
        "clippy"
        "rustc-codegen-cranelift-preview"
      ];
    }
  );
  craneLib = (crane.mkLib pkgs).overrideToolchain toolchain;
  src = pkgs.lib.fileset.toSource {
    root = ../server;
    fileset = pkgs.lib.fileset.unions [
      ../server/.cargo
      ../server/.rustfmt.toml
      ../server/Cargo.lock
      ../server/Cargo.toml
      ../server/build.rs
      ../server/crates
      ../server/src
    ];
  };
  common = {
    inherit src;
    nativeBuildInputs = with pkgs; [
      pkg-config
      clang
      mold
    ];
    buildInputs = with pkgs; [
      opencc
      openssl
    ];
    CARGO_INCREMENTAL = "0";
    RUSTFLAGS = "-W warnings -Zshare-generics=y -Clink-arg=-fuse-ld=mold";
    doInstallCargoArtifacts = false;
  };
  ci = common // {
    CARGO_PROFILE = "";
    CARGO_PROFILE_TEST_OPT_LEVEL = "0";
    CARGO_PROFILE_TEST_BUILD_OVERRIDE_OPT_LEVEL = "0";
    cargoExtraArgs = "--locked --workspace";
  };
  testArgs = "--features integration-test";
  cargoArtifacts = craneLib.buildDepsOnly (
    ci
    // {
      buildPhaseCargoCommand = "cargo check ${ci.cargoExtraArgs}";
      cargoTestExtraArgs = "${testArgs} --no-run";
    }
  );
in
{
  package = craneLib.buildPackage (
    common
    // {
      cargoExtraArgs = "--locked --features release";
      doCheck = false;
    }
  );
  checks = {
    server-fmt = craneLib.cargoFmt {
      inherit src;
      cargoExtraArgs = "--all";
      doInstallCargoArtifacts = false;
    };
    server-clippy = craneLib.cargoClippy (
      ci
      // {
        inherit cargoArtifacts;
        cargoClippyExtraArgs = "--quiet";
      }
    );
    server-test = craneLib.cargoTest (
      ci
      // {
        inherit cargoArtifacts;
        cargoTestExtraArgs = testArgs;
        nativeBuildInputs = ci.nativeBuildInputs ++ [
          pkgs.postgresql_18
          pkgs.valkey
        ];
        TEST_DATABASE_URL = "postgres://testuser@127.0.0.1:55432/testdb";
        TEST_REDIS_URL = "redis://127.0.0.1:56379";
        preCheck = ''
          cp ${../server/config.toml} config.toml

          export PGDATA="$TMPDIR/pgdata"
          initdb --no-sync --no-locale --encoding=UTF8 --username=testuser
          pg_ctl -o "-F -h 127.0.0.1 -k $TMPDIR -p 55432" -w start
          trap 'pg_ctl -m fast -w stop' EXIT
          createdb -h 127.0.0.1 -p 55432 -U testuser testdb

          valkey-server --bind 127.0.0.1 --port 56379 --save "" --dir "$TMPDIR" &
          valkey_pid=$!
          trap 'kill "$valkey_pid" && wait "$valkey_pid"; pg_ctl -m fast -w stop' EXIT
          timeout 10 bash -c '
            until valkey-cli -p 56379 ping | grep -qx PONG; do sleep 0.1; done
          '
        '';
      }
    );
  };
}
