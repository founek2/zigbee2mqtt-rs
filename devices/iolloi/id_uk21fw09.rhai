// Iolloi ID-UK21FW09 — Zigbee LED smart dimmer switch
// Port of the zigbee-herdsman-converters definition (src/devices/iolloi.ts, "ID-UK21FW09").

device(#{
    fingerprint: [
        #{ model_id: "Dimmer-Switch-ZB3.0", manufacturer_name: "HZC" },
    ],
    model: "ID-UK21FW09",
    vendor: "Iolloi",
    description: "Zigbee LED smart dimmer switch",
    white_label: [
        #{ vendor: "Iolloi", model: "ID-EU20FW09" },
    ],

    extend: [
        light(#{ effect: false, configure_reporting: true }),
    ],
});
