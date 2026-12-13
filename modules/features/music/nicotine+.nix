{...}: {
  flake.nixosModules.nicotine-plus = {pkgs, ...}: {
    environment.systemPackages = [pkgs.nicotine-plus];

    networking.firewall = {
      allowedTCPPorts = [2234];
      allowedUDPPorts = [2234];
    };
  };
}
