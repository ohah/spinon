import {inputReference} from "../input-reference.mjs";
import {observeEventHandlers,observeHandlerOrder} from "../../../../examples/bootstrap/event-handlers.fixture.mjs";

await inputReference(process.argv[2],`function observe() {
  const surface = (${observeEventHandlers})();
  const order = (${observeHandlerOrder})();
  return {userAgent:navigator.userAgent,compat:document.compatMode,...surface,...order};
}`);
