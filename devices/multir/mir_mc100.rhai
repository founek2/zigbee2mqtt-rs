// MultIR MIR-MC100 — Door sensor
// Port of the zigbee-herdsman-converters definition (src/devices/multir.ts, "MIR-MC100").

device(#{
    zigbee_model: ["MIR-MC100", "MIR-MC100-E"],
    model: "MIR-MC100",
    vendor: "MultIR",
    description: "Door sensor",
    white_label: [
        #{ vendor: "MultIR", model: "MIR-MC100-E", fingerprint: [#{ model_id: "MIR-MC100-E" }] },
    ],

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
    ],
});
