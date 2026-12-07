// PushOk Hardware POK012 — 20 dBm Zigbee router with battery backup for indoor/outdoor use
// Port of the zigbee-herdsman-converters definition (src/devices/pushok.ts, "POK012").

device(#{
    zigbee_model: ["POK012"],
    model: "POK012",
    vendor: "PushOk Hardware",
    description: "20 dBm Zigbee router with battery backup for indoor/outdoor use",
    ota: true,

    extend: [
        enum_lookup(#{ name: "battery_state", lookup: [["missing", 0], ["charging", 1], ["full", 2], ["discharging", 3]], cluster: "genMultistateInput", attribute: "presentValue", description: "Battery state", access: "STATE_GET", entity_category: "diagnostic", reporting: false }),
        ias_zone_alarm(#{ zone_type: "generic", zone_attributes: ["ac_status", "battery_defect"], alarm_timeout: false }),
        battery(#{ percentage: true, voltage: true, low_status: false, percentage_reporting: false }),
    ],
});
