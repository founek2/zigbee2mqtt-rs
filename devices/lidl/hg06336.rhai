// Lidl HG06336 — Silvercrest smart window and door sensor
// Port of the zigbee-herdsman-converters definition (src/devices/lidl.ts, "HG06336").

device(#{
    fingerprint: [
        #{ model_id: "TY0203", manufacturer_name: "_TZ1800_ejwkn2h2" },
        #{ model_id: "TY0203", manufacturer_name: "_TZ1800_ho6i0zk9" },
    ],
    model: "HG06336",
    vendor: "Lidl",
    description: "Silvercrest smart window and door sensor",

    extend: [
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1", "tamper"] }),
        battery(),
    ],
});
