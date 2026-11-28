{
  description = "dendritic nixos config";

  inputs.tack.url = "github:manic-systems/tack/v2.0.0";

  outputs = {
    self,
    tack,
    ...
  } @ args: let
    pins = (import ./.tack) {overrides = args.tackOverrides or {};};
    inputs = pins // {inherit tack;};
  in
    pins.flake-parts.lib.mkFlake {
      inherit inputs;
      self = self // {inherit inputs;};
    } (pins.import-tree ./modules);
}
