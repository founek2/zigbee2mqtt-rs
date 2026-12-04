// NodOn SDO-4-1-00 — Door & window opening sensor
// Port of the zigbee-herdsman-converters definition (src/devices/nodon.ts, "SDO-4-1-00").

device(#{
    zigbee_model: ["SDO-4-1-00"],
    model: "SDO-4-1-00",
    vendor: "NodOn",
    description: "Door & window opening sensor",
    ota: true,

    extend: [
        battery(#{ voltage_reporting: true }),
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1"], zone_status_reporting: #{ max: 3600 } }),
    ],
});
