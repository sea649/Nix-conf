{
  self,
  inputs,
  ...
}: {
  flake.nixosConfigurations.steamdeck = inputs.nixpkgs.lib.nixosSystem {
    modules =
      [
        inputs.jovian.nixosModules.default
        {jovian.devices.steamdeck.enable = true;}
        ({
          lib,
          pkgs,
          ...
        }: {
          boot.kernelParams = lib.mkAfter [
            "fbcon=rotate:0"
            "video=eDP-1:d"
          ];

          services.pipewire.package = lib.mkForce (
            lib.warn
            "Steam Deck: removing nixpkgs libcamera-0.8-compat.patch from Jovian PipeWire — remove this override once the duplicate patch is fixed upstream."
            (pkgs.jovianPackages.pipewire.overrideAttrs (old: {
              patches =
                builtins.filter
                (p: !(lib.hasSuffix "libcamera-0.8-compat.patch" (toString p)))
                (old.patches or []);
            }))
          );
        })
      ]
      ++ (with self.nixosModules; [
        steamdeck-options
        system
        desktop
        terminal-utils
        gaming
        blockbench
        freetube
        newsflash
        stremio
        discord
        matrix
        ./_hardware-configuration.nix
      ]);
  };
}
