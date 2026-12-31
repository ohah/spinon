import {inputReference} from "../input-reference.mjs";
import {observeLinkRelations,observeLinkText} from "../../../../examples/bootstrap/link-relations.fixture.mjs";

await inputReference(process.argv[2],`function observe() {
  const relations = (${observeLinkRelations})();
  const text = (${observeLinkText})();
  return {userAgent:navigator.userAgent,compat:document.compatMode,...relations,text};
}`);
