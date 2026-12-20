# local-wallpapers (JavaScript / TypeScript)

Scan wallpapers that already exist on this machine and get a
`{name: absolute_path}` dictionary. See the repository root README and
`docs/SPEC.md` for the full documentation.

```js
// ESM / TypeScript
import { getWallpapers } from "local-wallpapers";

// CommonJS
// const { getWallpapers } = require("local-wallpapers");

for (const [name, file] of Object.entries(getWallpapers())) {
  console.log(name, file);
}
```

- Ships ESM, CommonJS and `.d.ts` type declarations from one package.
- Zero runtime dependencies.
- Windows scanning in v0.1.1; helpers work on any platform.
- `makeVideoThumbnail` needs `ffmpeg` in `PATH` (`ffprobe` is optional).
