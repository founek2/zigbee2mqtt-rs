// Schneider Electric MEG5126-0300_MEG5152-0000 — Merten MEG5152 switch insert (2fold) with Merten System M push button (2fold)
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "MEG5126-0300_MEG5152-0000").

device(#{
    zigbee_model: ["2GANG/ESWITCH/2"],
    model: "MEG5126-0300_MEG5152-0000",
    vendor: "Schneider Electric",
    description: "Merten MEG5152 switch insert (2fold) with Merten System M push button (2fold)",
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["left", 1], ["right", 2], ["left_sw", 21], ["right_sw", 22]] }),
        identify(),
        on_off(#{ power_on_behavior: false, endpoint_names: ["left", "right"] }),
        commands_on_off(#{ endpoint_names: ["left_sw", "right_sw"] }),
    ],
});
