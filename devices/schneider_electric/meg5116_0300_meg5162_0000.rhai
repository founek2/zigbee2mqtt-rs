// Schneider Electric MEG5116-0300_MEG5162-0000 — Merten MEG5162 switch insert (2fold) with Merten System M push button (1fold)
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "MEG5116-0300_MEG5162-0000").

device(#{
    zigbee_model: ["1GANG/SWITCH/2"],
    model: "MEG5116-0300_MEG5162-0000",
    vendor: "Schneider Electric",
    description: "Merten MEG5162 switch insert (2fold) with Merten System M push button (1fold)",
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["left", 1], ["right", 2], ["left_sw", 21]] }),
        identify(),
        on_off(#{ power_on_behavior: false, endpoint_names: ["left", "right"] }),
        commands_on_off(#{ endpoint_names: ["left_sw"] }),
    ],
});
