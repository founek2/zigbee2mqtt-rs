// Tuya ZP01 — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZP01").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "TS0202", manufacturer_name: "_TZ3000_lf56vpxj" },
        #{ model_id: "TS0202", manufacturer_name: "_TZ3040_o4mkahkc" },
    ],
    model: "ZP01",
    vendor: "Tuya",
    description: "Motion sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::battery(),
        e::battery_voltage(),
        e::tamper(),
        e::enum_("sensitivity", access::ALL, ["low", "medium", "high"]).with_description("PIR sensor sensitivity"),
        e::enum_("keep_time", access::ALL, [30, 60, 120]).with_description("PIR keep time in seconds"),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1(), fz::battery(), fz::ias_occupancy_alarm_1_report(), local::fz_zm35hq_attr()],
    to_zigbee: [local::tz_zm35hq_attr()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::attempt([
            reporting::battery_percentage_remaining(#{ endpoint: 1 }),
            reporting::battery_voltage(#{ endpoint: 1 }),
        ]),
    ],
});
