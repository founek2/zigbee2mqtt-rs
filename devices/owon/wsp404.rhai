// OWON WSP404 — Smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/owon.ts, "WSP404").

device(#{
    zigbee_model: ["WSP404"],
    model: "WSP404",
    vendor: "OWON",
    description: "Smart plug",

    extend: [
        on_off(),
        electricity_meter(#{ cluster: "metering" }),
    ],
});
