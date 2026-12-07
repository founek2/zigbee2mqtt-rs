// PushOk Hardware POK016 — Battery powered window opener
// Port of the zigbee-herdsman-converters definition (src/devices/pushok.ts, "POK016").

device(#{
    zigbee_model: ["POK016"],
    model: "POK016",
    vendor: "PushOk Hardware",
    description: "Battery powered window opener",
    ota: true,

    extend: [
        window_covering(#{ controls: ["lift"], cover_inverted: false, state_source: "lift", configure_reporting: false, cover_mode: false }),
        battery(#{ percentage: true, voltage: true, low_status: false, percentage_reporting: false }),
        enum_lookup(#{ name: "force_level", lookup: [["low", 0], ["mid", 1], ["high", 2]], cluster: "genMultistateOutput", attribute: "presentValue", description: "Force level at which the window stops", access: "ALL", reporting: false }),
        enum_lookup(#{ name: "status", lookup: [["off", 0], ["on", 1], ["moving", 2], ["stuck", 3], ["middle", 4]], cluster: "genMultistateInput", attribute: "presentValue", description: "Actual window status", access: "STATE_GET", reporting: false }),
    ],
});
