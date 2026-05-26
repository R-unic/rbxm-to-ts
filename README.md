# rbxm-to-ts

Generate TypeScript type declarations from binary Roblox model files (`.rbxm`).

## Notes

**Please note this is a prototype and is not the final goal of this project.**

Currently the generator only generates interfaces overriding the types of the instances in the .rbxm file. This is because in the future it will be generating interfaces for instances such as ReplicatedStorage instead.

In the future this project will parse Rojo project files to see where .rbxm's are located in the game environment, and then generate types for all of the locations that .rbxm's live in. For example, if you had:

- These files:
/ assets
  / car.rbxm (a model with a meshpart inside, for example)

- And this Rojo project (minimal):

```json
{
 "name": "hello",
 "tree": {
  "$className": "DataModel",
  "ReplicatedStorage": {
   "$className": "ReplicatedStorage",
   "assets": {
      "$path": "assets"
    }
  }
 }
}
```

Then you'd run the program before compiling your project and you would get:

```ts
interface ReplicatedStorage extends Instance {
  readonly assets: Folder & {
    readonly car: Model & {
      readonly main: MeshPart;
    };
  };
}
```

**Please note that the project does not yet do this (parsing the Rojo project).**

## Usage

```bash
rbxm-to-ts <rbxm> <output>
```

### Example

```bash
rbxm-to-ts MyModel.rbxm MyModel.d.ts
```

Given a Roblox model with a `Part` named `Baseplate` and a `Script` named `MainScript`, the output will look like:

```ts
interface Model extends PVInstance {
  readonly Baseplate: Part;
  readonly MainScript: Script;
}
```

## Why Use This?

- **File Assets**: Especially useful if syncing asset files to Roblox
- **Autocompletion**: Your editor knows exactly what children a model has
- **CI-friendly**: Regenerate types on recompile to catch breaking references

## Limitations

- Only supports `.rbxm` (binary) files, not `.rbxmx` (XML)
- Currently output just generates an interface for every instance in the RBXM (hopefully process entire game files soon)
