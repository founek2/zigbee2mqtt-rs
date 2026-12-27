// ROBB ROB_200-026-0 — 2-gang in-wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-026-0").

device(#{
    zigbee_model: ["ROB_200-026-0"],
    model: "ROB_200-026-0",
    vendor: "ROBB",
    description: "2-gang in-wall switch",
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,
    multi_endpoint_skip: ["power", "energy"],

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::energy(),
        e::enum_("power_on_behavior", access::ALL, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement(), fz::metering(), fz::power_on_behavior()],
    to_zigbee: [tz::on_off(), tz::power_on_behavior(), tz::electrical_measurement_power()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        reporting::on_off(#{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 2 }),
        zcl::read("haElectricalMeasurement", ["acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        reporting::active_power(#{ endpoint: 1 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 1 }),
        reporting::current_summ_delivered(#{ endpoint: 1, min: 60, change: 1 }),
    ],
});
