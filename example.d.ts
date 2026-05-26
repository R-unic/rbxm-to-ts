interface Model extends PVInstance {
  readonly MyPart: Part & {
    readonly Script: Script;
  };
}
