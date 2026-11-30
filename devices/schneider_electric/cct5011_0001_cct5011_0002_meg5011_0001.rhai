// Schneider Electric CCT5011-0001/CCT5011-0002/MEG5011-0001 — Micro module switch
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "CCT5011-0001/CCT5011-0002/MEG5011-0001").

device(#{
    zigbee_model: ["PUCK/SWITCH/1"],
    model: "CCT5011-0001/CCT5011-0002/MEG5011-0001",
    vendor: "Schneider Electric",
    description: "Micro module switch",
    white_label: [
        #{ vendor: "ELKO", model: "EKO07144" },
    ],
    ota: true,

    extend: [
        on_off(#{ power_on_behavior: false }),
    ],
});
