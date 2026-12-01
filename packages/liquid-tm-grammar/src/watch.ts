import { watch } from 'node:fs';
import path from 'node:path';
import { clearTimeout, setTimeout } from 'node:timers';
import { buildGrammars, packageDir } from './build';

/** Rebuilds the grammars whenever one of their YAML sources changes. */
function main() {
  let timer: NodeJS.Timeout | undefined;

  const rebuild = () => {
    buildGrammars().catch((error) => console.error(error));
  };

  console.error('Watching the YAML files...');
  rebuild();

  watch(packageDir, { recursive: true }, (_event, file) => {
    if (!file || !file.endsWith('.yml') || file.split(path.sep).includes('node_modules')) return;
    // One save can fire several events. Build once after they stop.
    clearTimeout(timer);
    timer = setTimeout(rebuild, 50);
  });
}

main();
