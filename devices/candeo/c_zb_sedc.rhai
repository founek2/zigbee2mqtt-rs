// Candeo C-ZB-SEDC — Door contact sensor
// Port of the zigbee-herdsman-converters definition (src/devices/candeo.ts, "C-ZB-SEDC").

device(#{
    fingerprint: [
        #{ model_id: "C-ZB-SEDC", manufacturer_name: "Candeo" },
    ],
    model: "C-ZB-SEDC",
    vendor: "Candeo",
    description: "Door contact sensor",

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1"] }),
    ],
});
