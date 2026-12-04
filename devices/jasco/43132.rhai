// Jasco 43132 — Zigbee smart outlet
// Port of the zigbee-herdsman-converters definition (src/devices/jasco.ts, "43132").

device(#{
    zigbee_model: ["43132"],
    model: "43132",
    vendor: "Jasco",
    description: "Zigbee smart outlet",

    extend: [
        on_off(),
        electricity_meter(#{ cluster: "metering" }),
    ],
});
