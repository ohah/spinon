import {inputReference} from "../input-reference.mjs";
import {observeScriptClicks,observeClickTrees} from "../../../../examples/bootstrap/script-click.fixture.mjs";

await inputReference(process.argv[2],`function observe() {
  const clicks = (${observeScriptClicks})();
  const trees = (${observeClickTrees})();
  return {userAgent:navigator.userAgent,compat:document.compatMode,...clicks,...trees};
}`);
