// Tuya _TZE284_grxx6qek — Temperature & humidity smart switch 16A
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "_TZE284_grxx6qek").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_grxx6qek" },
    ],
    model: "_TZE284_grxx6qek",
    vendor: "Tuya",
    description: "Temperature & humidity smart switch 16A",

    exposes: [
        e::switch_(),
        e::temperature(),
        e::humidity(),
    ],

    extend: [
        tuya::base(#{ time_start: "1970" }),
        tuya::datapoints([
            [2, "state", #{ from: |v, meta| on_off(v), to: |v, meta| if v == "TOGGLE" { meta.state.state != "ON" } else { v == "ON" } }, #{ optimistic: false }],
            [27, "temperature", "divideBy10"],
            [46, "humidity", "raw"],
        ]),
    ],
});
