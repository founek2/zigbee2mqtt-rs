// Linkind ZS190000118 — Control outlet
// Port of the zigbee-herdsman-converters definition (src/devices/linkind.ts, "ZS190000118").

device(#{
    zigbee_model: ["ZBT-OnOffPlug-D0011", "ZBT-OnOffPlug-D0001"],
    model: "ZS190000118",
    vendor: "Linkind",
    description: "Control outlet",

    extend: [
        on_off(),
    ],
});
