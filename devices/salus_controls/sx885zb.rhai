// Salus Controls SX885ZB — miniSmartPlug
// Port of the zigbee-herdsman-converters definition (src/devices/salus_controls.ts, "SX885ZB").

device(#{
    zigbee_model: ["SX885ZB"],
    model: "SX885ZB",
    vendor: "Salus Controls",
    description: "miniSmartPlug",
    ota: true,

    extend: [
        on_off(),
        electricity_meter(#{ cluster: "metering" }),
    ],
});
