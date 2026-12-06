// AduroSmart 81868 — ERIA Plug-in Siren
// Port of the zigbee-herdsman-converters definition (src/devices/adurosmart.ts, "81868").

device(#{
    fingerprint: [
        #{ model_id: "Smart Siren", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "Smart Siren", manufacturer_name: "ERIA" },
        #{ model_id: "Smart Siren", manufacturer_name: "AduroSmart Eria" },
    ],
    model: "81868",
    vendor: "AduroSmart",
    description: "ERIA Plug-in Siren",

    extend: [
        ias_zone_alarm(#{ zone_type: "alarm", zone_attributes: ["alarm_1"] }),
        ias_warning(),
    ],
});
