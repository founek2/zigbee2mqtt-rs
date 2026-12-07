// Tuya IH012-RT02 — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "IH012-RT02").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "TS0202", manufacturer_name: "_TZ3000_o4mkahkc" },
    ],
    model: "IH012-RT02",
    vendor: "Tuya",
    description: "Motion sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
        e::battery_voltage(),
        e::enum_("sensitivity", access::ALL, ["low", "medium", "high"]).with_description("PIR sensor sensitivity"),
        e::enum_("keep_time", access::ALL, [30, 60, 120]).with_description("PIR keep time in seconds"),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1(), local::fz_zm35hq_attr(), fz::battery()],
    to_zigbee: [local::tz_zm35hq_attr()],

    extend: [
        quirk_checkin_interval(15000),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
