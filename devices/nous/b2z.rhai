// Nous B2Z — 1 gang switch with power monitoring
// Port of the zigbee-herdsman-converters definition "TS0001_power" (src/devices/tuya.ts); B2Z is its
// whitelabel identified by the manufacturer name `tuya.whitelabel("Nous", "B2Z", ..., ["_TZ3000_qlai3277", ...])`.
// The polling (and skipped reporting) of TS0001_power applies to other manufacturers / firmware only.

device(#{
    fingerprint: [
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_qlai3277" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_ahvrgyac" },
    ],
    model: "B2Z",
    vendor: "Nous",
    description: "1 gang switch with power monitoring",
    ota: true,
    from_zigbee: [fz::on_off(), fz::electrical_measurement(), fz::metering(), tuya::fz_power_outage_memory(), tuya::fz_switch_type()],
    to_zigbee: [tz::on_off(), tuya::tz_power_on_behavior_1(), tuya::tz_switch_type()],
    exposes: [
        e::switch_(),
        e::power(),
        e::current(),
        e::voltage(),
        e::energy(),
        e::enum_("switch_type", access::ALL, ["toggle", "state", "momentary"]).with_description("Type of the switch").with_category("config"),
        e::enum_("power_outage_memory", access::ALL, ["on", "off", "restore"]).with_description("Recover state after power outage"),
    ],
    extend: [
        tuya::base(),
        tuya::electricity_measurement_poll(#{ electrical_measurement: false, metering: false }),
    ],
    configure: [
        // tuya.configureMagicPacket
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsVoltage", 5, 3600, 5, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsCurrent", 5, 3600, 50, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 10, #{ endpoint: 1 }),
        zcl::report("seMetering", "currentSummDelivered", 5, 3600, 257, #{ endpoint: 1 }),
        zcl::save_attributes("haElectricalMeasurement", #{ acCurrentDivisor: 1000, acCurrentMultiplier: 1 }, #{ endpoint: 1 }),
        zcl::save_attributes("seMetering", #{ divisor: 100, multiplier: 1 }, #{ endpoint: 1 }),
    ],
});
