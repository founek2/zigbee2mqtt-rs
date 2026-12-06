// Frient SIRZB-112 — Customizable siren
// Port of the zigbee-herdsman-converters definition (src/devices/frient.ts, "SIRZB-112").

device(#{
    zigbee_model: ["SIRZB-112"],
    model: "SIRZB-112",
    vendor: "Frient",
    description: "Customizable siren",
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["43", 43], ["default", 43]] }),
        battery(),
        ias_zone_alarm(#{ zone_type: "alarm", zone_attributes: ["alarm_1", "alarm_2", "tamper", "battery_low"] }),
        ias_warning(),
    ],
});
