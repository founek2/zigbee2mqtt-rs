// NoDieby ND-01 — Infrasonic intrusion detector
// Port of the zigbee-herdsman-converters definition (src/devices/nodieby.ts, "ND-01").

device(#{
    zigbee_model: ["ND-01"],
    model: "ND-01",
    vendor: "NoDieby",
    description: "Infrasonic intrusion detector",

    extend: [
        device_endpoints(#{ endpoints: [["alarm", 1], ["siren", 2]] }),
        custom_cluster("nodiebyConfig", 64512, #{ "ledBrightness": #{ id: 1, type: 32, write: true, max: 100 }, "sirenVolume": #{ id: 2, type: 32, write: true, max: 100 }, "sensitivity": #{ id: 3, type: 32, write: true, max: 2 }, "alarmDuration": #{ id: 4, type: 33, write: true, max: 300 }, "alarmDelay": #{ id: 5, type: 32, write: true, max: 120 } }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["alarm", "siren"] }),
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1"] }),
        extend(#{ configure: [zcl::read("ssIasZone", ["zoneStatus"], #{ endpoint: 1 })] }),
        numeric(#{ name: "led_brightness", cluster: "nodiebyConfig", attribute: "ledBrightness", value_min: 0, value_max: 100, unit: "%", description: "Brightness of the status LED", access: "ALL", entity_category: "config", endpoint_names: ["alarm"] }),
        numeric(#{ name: "volume", cluster: "nodiebyConfig", attribute: "sirenVolume", value_min: 0, value_max: 100, unit: "%", description: "Siren volume", access: "ALL", entity_category: "config", endpoint_names: ["alarm"] }),
        enum_lookup(#{ name: "sensitivity", cluster: "nodiebyConfig", attribute: "sensitivity", lookup: [["low", 0], ["medium", 1], ["high", 2]], description: "Intrusion detection sensitivity", access: "ALL", entity_category: "config", endpoint_name: "alarm" }),
        numeric(#{ name: "alarm_duration", cluster: "nodiebyConfig", attribute: "alarmDuration", value_min: 1, value_max: 300, unit: "s", description: "Siren duration once triggered", access: "ALL", entity_category: "config", endpoint_names: ["alarm"] }),
        numeric(#{ name: "alarm_delay", cluster: "nodiebyConfig", attribute: "alarmDelay", value_min: 0, value_max: 120, unit: "s", description: "Delay before the alarm triggers after detection", access: "ALL", entity_category: "config", endpoint_names: ["alarm"] }),
    ],
});
