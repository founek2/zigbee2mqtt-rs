// Schneider Electric MEG5161-0000 — Merten PlusLink relay insert with Merten Wiser system M push button (1fold)
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "MEG5161-0000").

device(#{
    zigbee_model: ["1GANG/SWITCH/1"],
    model: "MEG5161-0000",
    vendor: "Schneider Electric",
    description: "Merten PlusLink relay insert with Merten Wiser system M push button (1fold)",
    ota: true,

    extend: [
        on_off(#{ power_on_behavior: false }),
    ],
});
