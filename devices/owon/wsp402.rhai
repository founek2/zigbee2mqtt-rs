// OWON WSP402 — Smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/owon.ts, "WSP402").

device(#{
    zigbee_model: ["WSP402"],
    model: "WSP402",
    vendor: "OWON",
    description: "Smart plug",

    extend: [
        on_off(#{ power_on_behavior: false }),
        electricity_meter(#{ cluster: "metering" }),
        force_power_source("Mains (single phase)"),
    ],
});
