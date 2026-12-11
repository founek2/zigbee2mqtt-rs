// Tuya TS0601_din_4 — Din rail switch with power monitoring and threshold settings
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_din_4").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_fhvdgeuh" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_abatw3kj" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_4bjixefp" },
    ],
    model: "TS0601_din_4",
    vendor: "Tuya",
    description: "Din rail switch with power monitoring and threshold settings",
    white_label: [
        #{ vendor: "RTX", model: "TS0601_RTX_DIN", description: "Din rail switch", fingerprint: [#{ manufacturer_name: "_TZE200_abatw3kj" }] },
    ],

    exposes: [
        e::switch_().set_access("state", access::STATE_SET),
        e::power(),
        e::current(),
        e::voltage(),
        e::energy(),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        e::temperature().with_description("Current temperature"),
        e::numeric("leakage", access::STATE).with_unit("mA").with_description("Current leakage"),
        e::list("faults", access::STATE, e::enum_("fault", access::STATE, ["short_circuit", "surge", "overload", "leakage_current", "temperature", "fire", "high_power", "self_test", "over_current", "unbalance", "over_voltage", "under_voltage", "miss_phase", "outage", "magnetism", "credit", "no_balance"])).with_description("List of current faults").with_category("diagnostic"),
        e::numeric("reclosing_allowed_times", access::STATE_SET).with_description("Reclosing tries").with_value_min(0).with_value_max(30),
        e::binary("reclosing_enable", access::STATE_SET, "ON", "OFF").with_label("Auto reclosing"),
        e::numeric("timer", access::STATE_SET).with_unit("s").with_value_min(0).with_value_max(86400),
        e::binary("clear_energy", access::STATE_SET, "ON", "OFF"),
        e::text("status", access::STATE).with_description("Status"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "energy", "divideBy100"],
            [6, (), "phaseVariant2"],
            [9, "faults", "circuitBreakerFaults"],
            [12, "clear_energy", "raw"],
            [15, "leakage", "raw"],
            [16, "state", "onOff"],
            [102, "reclosing_allowed_times", "raw"],
            [103, "temperature", "raw"],
            [104, "reclosing_enable", "onOff"],
            [105, "timer", "raw"],
            [127, "status", #{ lookup: #{ "standby": 0, "active": 1 } }],
            [134, "power_on_behavior", "powerOnBehaviorEnum"],
        ]),
    ],

    configure: [
        zcl::command("manuSpecificTuya", "dataQuery", #{  }, #{ endpoint: 1 }),
    ],
});
