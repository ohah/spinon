import { pluginLynxConfig } from '@lynx-js/config-rsbuild-plugin';
import { defineConfig } from '@lynx-js/rspeedy';
import { pluginReactLynx } from '@lynx-js/react-rsbuild-plugin';

export default defineConfig({
  source: { entry: { main: './lynx.jsx' } },
  plugins: [pluginReactLynx(), pluginLynxConfig({enableA11y: true, enableAccessibilityElement: true})],
});
