{ pkgs, inputs, ... }:

let
	blood = inputs.blood.packages.${pkgs.stdenv.hostPlatform.system}.blood;
in
{
	dotenv.disableHint = true;

	packages = [
		pkgs.bash
		pkgs.coreutils
		pkgs.gawk
		pkgs.time
		pkgs.just

		# Rust and Blood both use clang and lld for native linking.
		pkgs.rustc
		pkgs.clang
		pkgs.lld
		blood

		# Repository and version-control workflows.
		pkgs.git
		pkgs.jujutsu
	];
}
