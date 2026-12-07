// PushOk Hardware POK019 — Battery powered window handle
// Port of the zigbee-herdsman-converters definition (src/devices/pushok.ts, "POK019").

device(#{
    zigbee_model: ["POK019"],
    model: "POK019",
    vendor: "PushOk Hardware",
    description: "Battery powered window handle",
    ota: true,

    extend: [
        window_covering(#{ controls: ["lift"], cover_inverted: false, state_source: "lift", configure_reporting: false, cover_mode: false }),
        battery(#{ percentage: true, voltage: true, low_status: false, percentage_reporting: false }),
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1"], alarm_timeout: false, description: "Indicates whether the window is closed (= true) or opened (= false)" }),
        enum_lookup(#{ name: "window_opening_mode", lookup: [["two_position", 0], ["three_position", 1], ["four_position", 2], ["reversed_two_position", 3], ["reversed_three_position", 4], ["reversed_four_position", 5]], cluster: "genMultistateOutput", attribute: "presentValue", description: "Window opening mode depending on supported handle positions and installation orientation", access: "ALL", reporting: false }),
        enum_lookup(#{ name: "status", lookup: [["off", 0], ["on", 1], ["moving", 2], ["stuck", 3], ["middle", 4], ["micro_ventilation", 5], ["tilted", 6]], cluster: "genMultistateInput", attribute: "presentValue", description: "Actual window status", access: "STATE_GET", reporting: false }),
    ],
});
