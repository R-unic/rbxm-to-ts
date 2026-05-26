# rbxm-to-ts

Generate TypeScript type declarations from binary Roblox model files (`.rbxm`).

## Usage

```bash
rbxm-to-ts <output directory>
```

## Example

**Note:** rbxm-to-ts searches your CWD for a Rojo project file.

Given:

```
/ assets
  / car.rbxm (a model with a meshpart inside, for example)
```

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

Run:

```bash
rbxm-to-ts ./types
```

Output to `types/ReplicatedStorage.d.ts`:

```ts
interface Car extends Model {
  readonly main: MeshPart;
}
interface Assets extends Folder {
  readonly car: Car;
}
interface ReplicatedStorage extends Folder {
  readonly assets: Assets;
}
```

## Why Use This?

- **Autocompletion**: Your editor knows exactly what children a model has
- **CI-friendly**: Regenerate types on recompile to catch breaking references

## Limitations

- Only supports `.rbxm` (binary) files, not `.rbxmx` (XML)
- Nested project tree nodes with multiple folders containing .rbxms may not work (haven't tested)
