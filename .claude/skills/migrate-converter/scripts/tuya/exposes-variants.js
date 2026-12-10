// node exposes-variants.js <devices/x.js> <model> '<devices JSON>': the exposes of the definition's
// own `exposes` function (not its extends') for each device, as a JSON list of lists.
// A device is `{isDummyDevice: true}` or `{modelID, manufacturerName, applicationVersion}`.
const path = require("node:path");
const pkg = path.dirname(require.resolve("zigbee-herdsman-converters/package.json"));
const [file, model, devicesJson] = process.argv.slice(2);
const mod = require(path.join(pkg, "dist", "devices", file));
const def = (mod.definitions ?? mod.default ?? []).find((d) => d.model === model);
if (!def || typeof def.exposes !== "function") {
    console.error(`${model}: no exposes function in ${file}`);
    process.exit(1);
}
const stub = (d) =>
    d.isDummyDevice
        ? d
        : {
              ieeeAddr: "0x00158d0001234567",
              ...d,
              endpoints: [],
              getEndpoint: () => undefined,
              isDeviceType: () => true,
              customClusters: {},
          };
const out = JSON.parse(devicesJson).map((d) => JSON.parse(JSON.stringify(def.exposes(stub(d), {}))));
console.log(JSON.stringify(out));
