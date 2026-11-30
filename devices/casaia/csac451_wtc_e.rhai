// CASAIA CSAC451-WTC-E — Dry contact relay switch module in 6-24v AC
// Port of the zigbee-herdsman-converters definition (src/devices/casaia.ts, "CSAC451-WTC-E").

device(#{
    zigbee_model: ["CSAC451-WTC-E"],
    model: "CSAC451-WTC-E",
    vendor: "CASAIA",
    description: "Dry contact relay switch module in 6-24v AC",

    extend: [
        on_off(),
    ],
});
