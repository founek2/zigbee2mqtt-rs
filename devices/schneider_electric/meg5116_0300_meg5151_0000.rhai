// Schneider Electric MEG5116-0300_MEG5151-0000 — Merten MEG5151 switch insert with Merten System M push button (1fold)
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "MEG5116-0300_MEG5151-0000").

device(#{
    zigbee_model: ["1GANG/ESWITCH/1"],
    model: "MEG5116-0300_MEG5151-0000",
    vendor: "Schneider Electric",
    description: "Merten MEG5151 switch insert with Merten System M push button (1fold)",
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["switch", 1], ["switch_sw", 21]] }),
        identify(),
        on_off(#{ power_on_behavior: false }),
        commands_on_off(#{ endpoint_names: ["switch_sw"] }),
    ],
});
