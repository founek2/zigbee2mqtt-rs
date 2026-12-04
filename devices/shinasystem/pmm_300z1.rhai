// ShinaSystem PMM-300Z1 — SiHAS energy monitor
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "PMM-300Z1").

device(#{
    zigbee_model: ["PMM-300Z1"],
    model: "PMM-300Z1",
    vendor: "ShinaSystem",
    description: "SiHAS energy monitor",

    extend: [
        electricity_meter(#{ power: #{ cluster: "metering" } }),
    ],
});
