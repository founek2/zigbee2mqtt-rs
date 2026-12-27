// SONOFF S61SZBTPB — Zigbee smart plug with power monitoring
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

// `fzConvert` of `power` / `current`: the device keeps reporting them after turning off, so they
// are 0 unless the plug is ON (Koenkk/zigbee2mqtt#28470); also published as `ac_current_*`
fn fz_zero_when_off(name, attribute, alias) {
    #{
        cluster: "customClusterEwelink",
        types: ["attributeReport", "readResponse"],
        convert: |msg, meta| {
            if !(attribute in msg.data) {
                return ();
            }
            let v = if meta.state.state == "ON" { msg.data[attribute] / 1000.0 } else { 0 };
            let p = #{};
            p[name] = v;
            p[alias] = v;
            p
        },
    }
}

// herdsman-converters 26.139.0 names these for Home Assistant
fn ha_numeric(args) {
    let ha = switch args.name { "total_energy_consumption" => "Total energy consumption", "energy_today" => "Energy today", "energy_month" => "Energy month", "energy_yesterday" => "Energy yesterday" };
    if ha != () {
        args.homeassistant = #{ "name": ha };
    }
    numeric(args)
}

fn energy(name, attribute, description) {
    ha_numeric(#{
        name: name,
        cluster: "customClusterEwelink",
        attribute: attribute,
        description: description,
        unit: "kWh",
        scale: 1000,
        access: "STATE_GET",
    })
}

fn overload_enable(name, attribute, description) {
    binary(#{
        name: name,
        cluster: "customClusterEwelink",
        attribute: attribute,
        value_on: ["ON", 1],
        value_off: ["OFF", 0],
        description: description,
        access: "ALL",
        entity_category: "config",
    })
}

fn overload_threshold(name, attribute, description, unit, min, max, step) {
    numeric(#{
        name: name,
        cluster: "customClusterEwelink",
        attribute: attribute,
        description: description,
        unit: unit,
        scale: 1000,
        value_min: min,
        value_max: max,
        value_step: step,
        access: "ALL",
        entity_category: "config",
    })
}

device(#{
    zigbee_model: ["S61SZBTPB"],
    model: "S61SZBTPB",
    vendor: "SONOFF",
    description: "Zigbee smart plug with power monitoring",
    ota: true,
    extend: [
        custom_cluster("customClusterEwelink", 0xfc11, #{
            networkLed: #{ id: 0x0001, type: "bool", write: true },
            faultCode: #{ id: 0x0010, type: "uint32", max: 4294967295 },
            limitsOfThresholdValue: #{ id: 0x7003, type: "char_str", write: true },
            acCurrentCurrentValue: #{ id: 0x7004, type: "uint32", max: 4294967295 },
            acCurrentVoltageValue: #{ id: 0x7005, type: "uint32", max: 4294967295 },
            acCurrentPowerValue: #{ id: 0x7006, type: "uint32", max: 4294967295 },
            outlet_control_protect: #{ id: 0x7007, type: "uint8", write: true, max: 255 },
            energyToday: #{ id: 0x7009, type: "uint32", max: 4294967295 },
            energyMonth: #{ id: 0x700a, type: "uint32", max: 4294967295 },
            energyYesterday: #{ id: 0x700b, type: "uint32", max: 4294967295 },
            acCurrentMaxOverloadEnable: #{ id: 0x700c, type: "uint8", write: true, max: 255 },
            acCurrentMaxOverload: #{ id: 0x700d, type: "uint32", write: true, max: 4294967295 },
            acVoltageMaxOverloadEnable: #{ id: 0x700e, type: "uint8", write: true, max: 255 },
            acVoltageMaxOverload: #{ id: 0x700f, type: "uint32", write: true, max: 4294967295 },
            acPowerMaxOverloadEnable: #{ id: 0x7010, type: "uint8", write: true, max: 255 },
            acPowerMaxOverload: #{ id: 0x7011, type: "uint32", write: true, max: 4294967295 },
            totalEnergyConsumption: #{ id: 0x701e, type: "uint32", max: 4294967295 },
        }, #{
            commands: #{
                protocolData: #{ id: 0x01, parameters: [#{ name: "data", type: "list_uint8" }] },
                clearHistory: #{ id: 0x0c, parameters: [#{ name: "deviceType", type: "uint8" }, #{ name: "deviceLength", type: "uint8" }, #{ name: "eventType", type: "uint8" }] },
                readRecord: #{ id: 0x02, parameters: [#{ name: "data", type: "list_uint8" }] },
            },
        }),
        on_off(#{ power_on_behavior: true, skip_duplicate_transaction: true, configure_reporting: true }),
        binary(#{
            name: "network_indicator",
            cluster: "customClusterEwelink",
            attribute: "networkLed",
            description: "Network indicator settings, turn off/on the blue online status network indicator.",
            entity_category: "config",
            value_off: [false, 0],
            value_on: [true, 1],
        }),
        without_from_zigbee(numeric(#{
            name: "power",
            cluster: "customClusterEwelink",
            attribute: "acCurrentPowerValue",
            description: "Active power",
            unit: "W",
            access: "STATE_GET",
            reporting: #{ min: "10_SECONDS", max: "MAX", change: 0 },
        })),
        extend(#{ from_zigbee: [fz_zero_when_off("power", "acCurrentPowerValue", "ac_current_power_value")] }),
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
        extend(#{ from_zigbee: [fz_zero_when_off("current", "acCurrentCurrentValue", "ac_current_current_value")] }),
        numeric(#{
            name: "voltage",
            cluster: "customClusterEwelink",
            attribute: "acCurrentVoltageValue",
            description: "Voltage",
            unit: "V",
            access: "STATE_GET",
            scale: 1000,
        }),
        // seMetering currentSummDelivered with the endpoint's multiplier / divisor
        without_from_zigbee(numeric(#{
            name: "total_energy_consumption",
            cluster: "seMetering",
            attribute: "currentSummDelivered",
            description: "CurrentSummationDelivered",
            unit: "kWh",
            access: "STATE_GET",
            homeassistant: #{ "name": "Total energy consumption" },
        })),
        extend(#{ from_zigbee: [sonoff::fz_total_energy_consumption()] }),
        energy("energy_today", "energyToday", "Electricity consumption for the day"),
        energy("energy_month", "energyMonth", "Electricity consumption for the month"),
        energy("energy_yesterday", "energyYesterday", "Electricity consumption for the yesterday"),
        binary(#{
            name: "outlet_control_protect",
            cluster: "customClusterEwelink",
            attribute: "outlet_control_protect",
            description: "When enabled, the device turns off immediately when the configured threshold is reached. After protection is triggered, it can only be restored manually and cannot be turned on via Z2M.",
            value_off: [false, 0],
            value_on: [true, 1],
            entity_category: "config",
        }),
        overload_enable("ac_current_max_overload_enable", "acCurrentMaxOverloadEnable", "AC current overload protection enable"),
        overload_threshold("ac_current_max_overload", "acCurrentMaxOverload", "AC current overload threshold", "A", 0.1, 15, 0.1),
        overload_enable("ac_voltage_max_overload_enable", "acVoltageMaxOverloadEnable", "AC voltage overload protection enable"),
        overload_threshold("ac_voltage_max_overload", "acVoltageMaxOverload", "AC voltage overload threshold (runtime validated by detected supply band)", "V", 85, 277, 1),
        overload_enable("ac_power_max_overload_enable", "acPowerMaxOverloadEnable", "AC power overload protection enable"),
        overload_threshold("ac_power_max_overload", "acPowerMaxOverload", "AC power overload threshold (runtime validated by detected supply band)", "W", 10, 3600, 1),
        sonoff::read_consumption_record(),
        sonoff::clear_consumption_history(),
        sonoff::inching_control_set(),
    ],
    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("customClusterEwelink", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 1, 1800, 0, #{ endpoint: 1 }),
        zcl::read("customClusterEwelink", ["acCurrentCurrentValue", "acCurrentVoltageValue", "acCurrentPowerValue", 0x7003, "outlet_control_protect", "totalEnergyConsumption"], #{ endpoint: 1 }),
        zcl::report("customClusterEwelink", "energyMonth", 60, 3600, 50, #{ endpoint: 1 }),
        zcl::report("customClusterEwelink", "energyYesterday", 60, 3600, 50, #{ endpoint: 1 }),
        zcl::report("customClusterEwelink", "energyToday", 60, 3600, 50, #{ endpoint: 1 }),
        zcl::report("customClusterEwelink", "totalEnergyConsumption", 60, 3600, 50, #{ endpoint: 1 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 1 }),
        reporting::current_summ_delivered(#{ endpoint: 1 }),
    ],
});
