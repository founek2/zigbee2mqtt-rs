// PushOk Hardware POK017 — Battery powered greenhouse vent
// Port of the zigbee-herdsman-converters definition (src/devices/pushok.ts, "POK017").

device(#{
    zigbee_model: ["POK017"],
    model: "POK017",
    vendor: "PushOk Hardware",
    description: "Battery powered greenhouse vent",
    ota: true,

    extend: [
        window_covering(#{ controls: ["lift"], cover_inverted: false, state_source: "lift", configure_reporting: false, cover_mode: false }),
        battery(#{ percentage: true, voltage: true, low_status: false, percentage_reporting: false }),
        enum_lookup(#{ name: "thermostat_preset", lookup: [["off", 0], ["level_1", 1], ["level_2", 2], ["level_3", 3], ["level_4", 4], ["level_5", 5], ["level_6", 6], ["level_7", 7], ["level_8", 8], ["level_9", 9]], cluster: "genMultistateOutput", attribute: "presentValue", description: "Heat sensitivity level for automatic vent opening", access: "ALL", reporting: false }),
        enum_lookup(#{ name: "status", lookup: [["off", 0], ["on", 1], ["moving", 2], ["stuck", 3], ["middle", 4]], cluster: "genMultistateInput", attribute: "presentValue", description: "Actual window status", access: "STATE_GET", reporting: false }),
    ],
});
