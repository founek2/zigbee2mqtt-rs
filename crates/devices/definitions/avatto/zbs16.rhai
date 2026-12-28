// AVATTO ZBS16 — Smart Boiler Switch
// Port of the zigbee-herdsman-converters definition (src/devices/avatto.ts, "ZBS16").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_udaucpdi" },
    ],
    model: "ZBS16",
    vendor: "AVATTO",
    description: "Smart Boiler Switch",

    exposes: [
        tuya::exposes::switch_(),
        e::energy(),
        e::power(),
        e::voltage(),
        e::numeric("current", access::STATE).with_unit("mA").with_description("Instantaneous measured electrical current"),
        e::ac_frequency(),
        e::enum_("switch_on_time", access::STATE_SET, ["off", "30 minutes", "60 minutes", "90 minutes", "120 minutes", "on"]).with_description("Switch on time selection"),
        e::numeric("countdown", access::STATE_SET).with_unit("seconds").with_description("Countdown to turn device off after a certain time").with_value_min(0).with_value_max(7210).with_value_step(1),
        e::numeric("total_switch_on_time", access::STATE).with_unit("minutes").with_description("Total switch on time"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff"],
            [20, "energy", "divideBy1000"],
            [21, "current", "raw"],
            [22, "power", "divideBy10"],
            [23, "voltage", "divideBy10"],
            [101, "ac_frequency", "divideBy10"],
            [102, "switch_on_time", #{
                from: |v, meta| {
                    let times = ["off", "30 minutes", "60 minutes", "90 minutes", "120 minutes", "on"];
                    if !is_integer(v) || v < 0 || v > 5 { throw `Value '${js_string(v)}' is not allowed, expected one of 0,1,2,3,4,5`; }
                    tuya::with_state(times[v], #{ state: on_off(v) })
                },
                to: |v, meta| tuya::enum_(get_from_lookup(v, [
                    ["off", 0], ["30 minutes", 1], ["60 minutes", 2], ["90 minutes", 3], ["120 minutes", 4], ["on", 5],
                ])),
            }],
            [103, "countdown", "raw"],
            [104, "total_switch_on_time", "raw"],
        ]),
    ],
});
