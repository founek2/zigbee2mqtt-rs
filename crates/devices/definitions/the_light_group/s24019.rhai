// The Light Group S24019 — SLC SmartOne led dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/the_light_group.ts, "S24019").

device(#{
    zigbee_model: ["S24019"],
    model: "S24019",
    vendor: "The Light Group",
    description: "SLC SmartOne led dimmer",

    exposes: [
        e::light().with_brightness().with_level_config(),
    ],

    from_zigbee: [fz::on_off(), fz::brightness(), fz::metering(), fz::electrical_measurement()],
    to_zigbee: [tz::light_onoff_brightness(), tz::level_config()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        reporting::brightness(#{ endpoint: 1 }),
        reporting::read_electrical_measurement_multiplier_divisors(#{ endpoint: 1 }),
        reporting::active_power(#{ endpoint: 1, min: 5, max: 3600, change: 1000 }),
        reporting::rms_current(#{ endpoint: 1, min: 5, max: 3600, change: 100 }),
        reporting::rms_voltage(#{ endpoint: 1, min: 5, max: 3600, change: 100 }),
        zcl::read("genOnOff", ["onOff"], #{ endpoint: 1 }),
    ],
});
