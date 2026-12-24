self:
{ config, lib, pkgs, ... }:

let
  cfg = config.programs.okshell;
in
{
  options.programs.okshell = {
    enable = lib.mkEnableOption "OkShell — a customizable shell for Hyprland and niri";

    package = lib.mkOption {
      type = lib.types.package;
      default = self.packages.${pkgs.stdenv.hostPlatform.system}.okshell;
      defaultText = lib.literalExpression "okshell.packages.\${system}.okshell";
      description = "The okshell package to use.";
    };
  };

  config = lib.mkIf cfg.enable {
    environment.systemPackages = [ cfg.package ];
    services.accounts-daemon.enable = true;
    services.upower.enable = true;
    services.power-profiles-daemon.enable = true;
    services.udisks2.enable = true;
  };
}
