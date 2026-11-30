// Schneider Electric MEG5126-0300 — Merten MEG5165 PlusLink relais insert with Merten Wiser System M push button (2fold)
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "MEG5126-0300").

device(#{
    zigbee_model: ["2GANG/SWITCH/2", "2GANG/SWITCH/1"],
    model: "MEG5126-0300",
    vendor: "Schneider Electric",
    description: "Merten MEG5165 PlusLink relais insert with Merten Wiser System M push button (2fold)",
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        on_off(#{ endpoint_names: ["l1", "l2"], power_on_behavior: false }),
    ],
});
