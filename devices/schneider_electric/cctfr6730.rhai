// Schneider Electric CCTFR6730 — Wiser power micromodule
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "CCTFR6730").

device(#{
    zigbee_model: ["CCTFR6730"],
    model: "CCTFR6730",
    vendor: "Schneider Electric",
    description: "Wiser power micromodule",
    white_label: [
        #{ vendor: "ELKO", model: "EKO20004" },
    ],
    ota: true,

    extend: [
        on_off(#{ power_on_behavior: true }),
        electricity_meter(#{ cluster: "metering" }),
        identify(),
    ],
});
