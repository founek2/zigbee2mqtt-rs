// Profalux MAI-ZTP20 — Cover remote
// Port of the zigbee-herdsman-converters definition (src/devices/profalux.ts, "MAI-ZTP20").

device(#{
    zigbee_model: ["MAI-ZTP20C", "MAI-ZTP22C"],
    model: "MAI-ZTP20",
    vendor: "Profalux",
    description: "Cover remote",
    white_label: [
        #{ vendor: "Profalux", model: "MAI-ZTP22C", fingerprint: [#{ model_id: "MAI-ZTP22C" }] },
    ],

    extend: [
        battery(#{ voltage: true, voltage_to_percentage: #{ min: 2200, max: 3100 }, percentage_reporting: false }),
        force_power_source("Battery"),
    ],
    poll: [#{ interval: 86400, actions: [zcl::optional(zcl::read("genPowerCfg", ["batteryVoltage"], #{ send_policy: "queue" }))] }],
});
