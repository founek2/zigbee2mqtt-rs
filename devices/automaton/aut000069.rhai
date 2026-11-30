// AutomatOn AUT000069 — Underfloor heating / Irrigation valves controller - 5 zones
// Port of the zigbee-herdsman-converters definition (src/devices/automaton.ts, "AUT000069").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_j0ktmul1" },
    ],
    model: "AUT000069",
    vendor: "AutomatOn",
    description: "Underfloor heating / Irrigation valves controller - 5 zones",
    endpoints: #{ l1: 1, l2: 2, l3: 3, l4: 4, l5: 5 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ power_on_behavior2: true, child_lock: true, on_off_countdown: true, endpoints: ["l1", "l2", "l3", "l4", "l5"] }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 4 }),
        zcl::bind("genOnOff", #{ endpoint: 5 }),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
