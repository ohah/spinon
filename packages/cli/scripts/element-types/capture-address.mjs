import {inputReference} from "../input-reference.mjs";
import {observeLinkAddresses} from "../../../../examples/bootstrap/link-address.fixture.mjs";

await inputReference(process.argv[2],observeLinkAddresses);
