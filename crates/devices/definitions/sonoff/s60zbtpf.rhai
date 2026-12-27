// SONOFF S60ZBTPF — Zigbee smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).
// Overload protection (0xFC11/0x7003) is decoded from the raw frame at herdsman's offsets.

// `fzConvert` of `current` / `power`: the device keeps reporting them after turning off, so they
// are 0 unless the plug is ON (Koenkk/zigbee2mqtt#28470)
fn fz_zero_when_off(name, attribute) {
    #{
        cluster: "customClusterEwelink",
        types: ["attributeReport", "readResponse"],
        convert: |msg, meta| {
            if !(attribute in msg.data) {
                return ();
            }
            let p = #{};
            p[name] = if meta.state.state == "ON" { msg.data[attribute] / 1000.0 } else { 0 };
            p
        },
    }
}

// herdsman-converters 26.139.0 names these for Home Assistant
fn ha_numeric(args) {
    let ha = switch args.name { "energy_yesterday" => "Energy yesterday", "energy_today" => "Energy today", "energy_month" => "Energy this month" };
    if ha != () {
        args.homeassistant = #{ "name": ha };
    }
    numeric(args)
}

fn energy(name, label, attribute, description) {
    ha_numeric(#{
        name: name,
        label: label,
        cluster: "customClusterEwelink",
        attribute: attribute,
        description: description,
        unit: "kWh",
        scale: 1000,
        access: "STATE_GET",
    })
}

device(#{
    zigbee_model: ["S60ZBTPF"],
    model: "S60ZBTPF",
    vendor: "SONOFF",
    description: "Zigbee smart plug",
    ota: true,
    from_zigbee: [sonoff::fz_on_off_clear_electricity(), fz::metering()],
    exposes: [e::energy()],
    extend: [
        on_off(#{ power_on_behavior: true, skip_duplicate_transaction: true, configure_reporting: true }),
        sonoff::ewelink_cluster(),
        binary(#{
            name: "network_indicator",
            cluster: "customClusterEwelink",
            attribute: "networkLed",
            description: "Network indicator settings, turn off/on the blue online status network indicator.",
            entity_category: "config",
            value_off: [false, 0],
            value_on: [true, 1],
        }),
        // https://github.com/Koenkk/zigbee2mqtt/issues/28470#issuecomment-3369116710
        without_from_zigbee(numeric(#{
            name: "current",
            cluster: "customClusterEwelink",
            attribute: "acCurrentCurrentValue",
            description: "Current",
            unit: "A",
            access: "STATE_GET",
            reporting: #{ min: "10_SECONDS", max: "MAX", change: 2 },
        })),
        extend(#{ from_zigbee: [fz_zero_when_off("current", "acCurrentCurrentValue")] }),
        numeric(#{
            name: "voltage",
            cluster: "customClusterEwelink",
            attribute: "acCurrentVoltageValue",
            description: "Voltage",
            unit: "V",
            scale: 1000,
            access: "STATE_GET",
        }),
        without_from_zigbee(numeric(#{
            name: "power",
            cluster: "customClusterEwelink",
            attribute: "acCurrentPowerValue",
            description: "Active power",
            unit: "W",
            access: "STATE_GET",
            reporting: #{ min: "10_SECONDS", max: "MAX", change: 1 },
        })),
        extend(#{ from_zigbee: [fz_zero_when_off("power", "acCurrentPowerValue")] }),
        energy("energy_yesterday", "Energy yesterday", "energyYesterday", "Electricity consumption for the yesterday"),
        energy("energy_today", "Energy today", "energyToday", "Electricity consumption for the day"),
        energy("energy_month", "Energy this month", "energyMonth", "Electricity consumption for the month"),
        sonoff::inching_control_set(),
        binary(#{
            name: "outlet_control_protect",
            cluster: "customClusterEwelink",
            attribute: "outlet_control_protect",
            description: "Outlet overload protection Settings",
            value_off: [false, 0],
            value_on: [true, 1],
            entity_category: "config",
        }),
        sonoff::overload_protection(4000, 17),
    ],
    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("customClusterEwelink", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 1, 1800, 0, #{ endpoint: 1 }),
        zcl::read("customClusterEwelink", ["acCurrentCurrentValue", "acCurrentVoltageValue", "acCurrentPowerValue", 0x7003, "outlet_control_protect"], #{ endpoint: 1 }),
        zcl::report("customClusterEwelink", "energyMonth", 60, 3600, 50, #{ endpoint: 1 }),
        zcl::report("customClusterEwelink", "energyYesterday", 60, 3600, 50, #{ endpoint: 1 }),
        zcl::report("customClusterEwelink", "energyToday", 60, 3600, 50, #{ endpoint: 1 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 1 }),
        reporting::current_summ_delivered(#{ endpoint: 1 }),
    ],
});
