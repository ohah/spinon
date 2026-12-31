import {inputReference} from "../input-reference.mjs";
import {observeHtmlAttributes} from "../../../../examples/bootstrap/html-attributes.fixture.mjs";

await inputReference(process.argv[2],observeHtmlAttributes);
