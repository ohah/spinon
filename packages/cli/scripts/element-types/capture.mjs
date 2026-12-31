import {inputReference} from "../input-reference.mjs";
import {observeElementTypes} from "../../../../examples/bootstrap/element-types.fixture.mjs";

await inputReference(process.argv[2],observeElementTypes);
