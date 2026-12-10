// Tuya TS0601_din_1 — Zigbee DIN energy meter
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_din_1").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_bkkmqmyo" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_eaac7dkw" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_bkkmqmyo" },
    ],
    model: "TS0601_din_1",
    vendor: "Tuya",
    description: "Zigbee DIN energy meter",
    white_label: [
        #{ vendor: "Tuya", model: "RC-MCB" },
        #{ vendor: "Hiking", model: "DDS238-2", description: "Single phase DIN-rail energy meter with switch function", fingerprint: [#{ manufacturer_name: "_TZE200_bkkmqmyo" }, #{ manufacturer_name: "_TZE204_bkkmqmyo" }] },
    ],

    exposes: [
        e::switch_().set_access("state", access::STATE_SET),
        e::list("faults", access::STATE, e::enum_("fault", access::STATE, ["short_circuit", "surge", "overload", "leakage_current", "temperature", "fire", "high_power", "self_test", "over_current", "unbalance", "over_voltage", "under_voltage", "miss_phase", "outage", "magnetism", "credit", "no_balance"])).with_description("List of current faults").with_category("diagnostic"),
        e::ac_frequency(),
        e::energy(),
        e::power(),
        e::numeric("power_factor", access::STATE).with_unit("%").with_description("Instantaneous measured power factor"),
        e::voltage(),
        e::current(),
        e::produced_energy(),
        e::numeric("power_reactive", access::STATE).with_unit("VAR").with_description("Instantaneous measured reactive power"),
        e::numeric("energy_reactive", access::STATE).with_unit("kVArh").with_description("Sum of reactive energy"),
        e::numeric("total_energy", access::STATE).with_unit("kWh").with_description("Total consumed and produced energy"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "energy", "divideBy100"],
            [6, (), "phaseVariant1"],
            [16, "state", "onOff"],
            [101, "total_energy", "divideBy100"],
            [102, "produced_energy", "divideBy100"],
            [103, "power", "raw"],
            [105, "ac_frequency", "divideBy100"],
            [109, "energy_reactive", "divideBy100"],
            [110, "power_reactive", "raw"],
            [111, "power_factor", "divideBy10"],
            [9, "faults", "circuitBreakerFaults"],
            [17, (), ()],
            [18, (), ()],
        ]),
    ],
});
