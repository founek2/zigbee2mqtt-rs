// OWON WSP406 — Smart plug with energy metering
// Port of the zigbee-herdsman-converters definition (src/devices/owon.ts, "WSP406").

device(#{
    zigbee_model: ["WSP406", "WSP406-UK", "WSP406-E"],
    model: "WSP406",
    vendor: "OWON",
    description: "Smart plug with energy metering",
    publish_duplicate_transaction: true,

    extend: [
        on_off(#{ power_on_behavior: false }),
        electricity_meter(#{ cluster: "metering" }),
        force_power_source("Mains (single phase)"),
    ],
});
