// SONOFF BASIC-ZB1GSP — Zigbee smart plug with power monitoring
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts). Firmware 1.3.0 added
// export energy and the electricity record reads, which replace the legacy consumption records.

// `fzConvert` of `power`: a signed milli value in a UINT32 attribute (`signedInt32MilliToValue`)
fn fz_power() {
    #{
        cluster: "customClusterEwelink",
        types: ["attributeReport", "readResponse"],
        convert: |msg, meta| {
            if !("acCurrentPowerValue" in msg.data) {
                return ();
            }
            let v = msg.data.acCurrentPowerValue;
            #{ power: (if v > 0x7fffffff { v - 0x100000000 } else { v }) / 1000.0 }
        },
    }
}

// `fzConvert` of `current`: the device keeps reporting it after turning off, so it is 0 unless
// the plug is ON (Koenkk/zigbee2mqtt#28470)
fn fz_current() {
    #{
        cluster: "customClusterEwelink",
        types: ["attributeReport", "readResponse"],
        convert: |msg, meta| {
            if !("acCurrentCurrentValue" in msg.data) {
                return ();
            }
            let current = if meta.state.state == "ON" { msg.data.acCurrentCurrentValue / 1000.0 } else { 0 };
            #{ current: current, ac_current_current_value: current }
        },
    }
}

fn energy(name, label, attribute, description) {
    let args = #{
        name: name,
        cluster: "customClusterEwelink",
        attribute: attribute,
        description: description,
        unit: "kWh",
        scale: 1000,
        access: "STATE_GET",
    };
    if label != () {
        args.label = label;
    }
    numeric(args)
}

// featureGates.basiczb1gsp_support_output_energy
fn output_energy(name, label, attribute, description) {
    sonoff::when_firmware(energy(name, label, attribute, description), "1.3.0", #{ type: "higher" })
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

// basicZB1GSPConfigureReadAttributes
fn configure_read_attributes() {
    ["acCurrentCurrentValue", "acCurrentVoltageValue", "acCurrentPowerValue", 0x7003, "outlet_control_protect",
     "totalEnergyConsumption", "energyToday", "energyMonth", "energyYesterday"]
}

device(#{
    zigbee_model: ["BASIC-ZB1GSP"],
    model: "BASIC-ZB1GSP",
    vendor: "SONOFF",
    description: "Zigbee smart plug with power monitoring",
    ota: true,
    extend: [
        custom_cluster("customClusterEwelink", 0xfc11, #{
            networkLed: #{ id: 0x0001, type: "bool" },
            faultCode: #{ id: 0x0010, type: "uint32" },
            limitsOfThresholdValue: #{ id: 0x7003, type: "char_str" },
            acCurrentCurrentValue: #{ id: 0x7004, type: "uint32" },
            acCurrentVoltageValue: #{ id: 0x7005, type: "uint32" },
            acCurrentPowerValue: #{ id: 0x7006, type: "uint32" },
            outlet_control_protect: #{ id: 0x7007, type: "uint8" },
            energyToday: #{ id: 0x7009, type: "uint32" },
            energyMonth: #{ id: 0x700a, type: "uint32" },
            energyYesterday: #{ id: 0x700b, type: "uint32" },
            acCurrentMaxOverloadEnable: #{ id: 0x700c, type: "uint8" },
            acCurrentMaxOverload: #{ id: 0x700d, type: "uint32" },
            acVoltageMaxOverloadEnable: #{ id: 0x700e, type: "uint8" },
            acVoltageMaxOverload: #{ id: 0x700f, type: "uint32" },
            acPowerMaxOverloadEnable: #{ id: 0x7010, type: "uint8" },
            acPowerMaxOverload: #{ id: 0x7011, type: "uint32" },
            totalEnergyConsumption: #{ id: 0x701e, type: "uint32" },
            outputEnergyToday: #{ id: 0x7018, type: "uint32" },
            outputEnergyMonth: #{ id: 0x7019, type: "uint32" },
            totalOutputEnergyConsumption: #{ id: 0x701f, type: "uint32" },
        }),
        on_off(#{ power_on_behavior: true, skip_duplicate_transaction: true, configure_reporting: false }),
        sonoff::inching_control_set(),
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
        extend(#{ from_zigbee: [fz_power()] }),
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
        extend(#{ from_zigbee: [fz_current()] }),
        numeric(#{
            name: "voltage",
            cluster: "customClusterEwelink",
            attribute: "acCurrentVoltageValue",
            description: "Voltage",
            unit: "V",
            access: "STATE_GET",
            scale: 1000,
        }),
        energy("energy_today", "Energy today", "energyToday", "Electricity consumption for the day"),
        output_energy("output_energy_today", "Export energy today", "outputEnergyToday", "Energy fed back today through the plug."),
        energy("energy_month", "Energy this month", "energyMonth", "Electricity consumption for the month"),
        output_energy("output_energy_month", "Export energy this month", "outputEnergyMonth", "Energy fed back this month through the plug."),
        energy("energy_yesterday", (), "energyYesterday", "Electricity consumption for the yesterday"),
        energy("total_energy", "Total energy", "totalEnergyConsumption", "Total energy used since the device started."),
        output_energy("total_output_energy", "Total export energy", "totalOutputEnergyConsumption", "Total energy fed back through the plug."),
        binary(#{
            name: "outlet_control_protect",
            cluster: "customClusterEwelink",
            attribute: "outlet_control_protect",
            description: "Outlet overload protection Settings",
            value_off: [false, 0],
            value_on: [true, 1],
            entity_category: "config",
        }),
        overload_enable("ac_current_max_overload_enable", "acCurrentMaxOverloadEnable", "AC current overload protection enable"),
        overload_threshold("ac_current_max_overload", "acCurrentMaxOverload", "AC current overload threshold", "A", 0.1, 32, 0.1),
        overload_enable("ac_voltage_max_overload_enable", "acVoltageMaxOverloadEnable", "AC voltage overload protection enable"),
        overload_threshold("ac_voltage_max_overload", "acVoltageMaxOverload", "AC voltage overload threshold (runtime validated by detected supply band)", "V", 85, 277, 1),
        overload_enable("ac_power_max_overload_enable", "acPowerMaxOverloadEnable", "AC power overload protection enable"),
        overload_threshold("ac_power_max_overload", "acPowerMaxOverload", "AC power overload threshold (runtime validated by detected supply band)", "W", 10, 7680, 1),
        // featureGates.basiczb1gsp_legacy_read_consumption / basiczb1gsp_support_output_energy
        sonoff::when_firmware(sonoff::read_consumption_record(), "1.3.0", #{ type: "lower" }),
        sonoff::when_firmware(sonoff::read_record_with_multi_consumption(#{ with_cost: false }), "1.3.0", #{ type: "higher" }),
        sonoff::clear_consumption_history(),
    ],
    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("customClusterEwelink", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        // onOff configReport is not supported on firmware >= 1.0.5, the device reports proactively
        sonoff::if_firmware("1.0.5", #{ type: "lower" }, [
            zcl::report("genOnOff", "onOff", 0, 65000, 1, #{ endpoint: 1 }),
        ]),
        zcl::report("customClusterEwelink", "energyMonth", 60, 3600, 50, #{ endpoint: 1 }),
        zcl::report("customClusterEwelink", "energyYesterday", 60, 3600, 50, #{ endpoint: 1 }),
        zcl::report("customClusterEwelink", "energyToday", 60, 3600, 50, #{ endpoint: 1 }),
        zcl::report("customClusterEwelink", "totalEnergyConsumption", 60, 3600, 50, #{ endpoint: 1 }),
        sonoff::if_firmware("1.3.0", #{ type: "higher" }, [
            zcl::for_endpoints([1], [sonoff::read_attributes_in_batches("customClusterEwelink",
                configure_read_attributes() + ["outputEnergyToday", "outputEnergyMonth", "totalOutputEnergyConsumption"])]),
        ], [
            zcl::for_endpoints([1], [sonoff::read_attributes_in_batches("customClusterEwelink", configure_read_attributes())]),
        ]),
        zcl::read("seMetering", ["multiplier", "divisor"], #{ endpoint: 1 }),
        zcl::report("seMetering", "currentSummDelivered", 5, 3600, 257, #{ endpoint: 1 }),
    ],
});
