// SONOFF MINI-ZB1GSP — Zigbee smart switch with power monitoring
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

import "local";

// herdsman-converters 26.139.0 names these for Home Assistant
fn ha_numeric(args) {
    let ha = switch args.name { "energy_today" => "Energy today", "output_energy_today" => "Export energy today", "energy_month" => "Energy this month", "output_energy_month" => "Export energy this month", "total_energy" => "Total energy", "total_output_energy" => "Total export energy" };
    if ha != () {
        args.homeassistant = #{ "name": ha };
    }
    numeric(args)
}

fn measurement(name, label, attribute, description, unit, scale) {
    let args = #{
        name: name,
        cluster: "customClusterEwelink",
        attribute: attribute,
        description: description,
        unit: unit,
        scale: scale,
        access: "STATE_GET",
    };
    if label != () {
        args.label = label;
    }
    ha_numeric(args)
}

device(#{
    zigbee_model: ["MINI-ZB1GSP"],
    model: "MINI-ZB1GSP",
    vendor: "SONOFF",
    description: "Zigbee smart switch with power monitoring",
    ota: true,
    from_zigbee: [sonoff::fz_on_off_clear_electricity()],
    extend: [
        custom_cluster("customClusterEwelink", 0xfc11, #{
            networkLed: #{ id: 0x0001, type: "bool", write: true },
            faultCode: #{ id: 0x0010, type: "uint32" },
            radioPower: #{ id: 0x0012, type: "int16", write: true },
            delayedPowerOnState: #{ id: 0x0014, type: "bool", write: true },
            delayedPowerOnTime: #{ id: 0x0015, type: "uint16", write: true },
            externalTriggerMode: #{ id: 0x0016, type: "uint8", write: true },
            detachRelayMode2: #{ id: 0x0019, type: "bitmap8", write: true },
            detachRelayActionEvent: #{ id: 0x0028, type: "uint8" },
            acCurrentCurrentValue: #{ id: 0x7004, type: "uint32" },
            acCurrentVoltageValue: #{ id: 0x7005, type: "uint32" },
            acCurrentPowerValue: #{ id: 0x7006, type: "uint32" },
            energyToday: #{ id: 0x7009, type: "uint32" },
            energyMonth: #{ id: 0x700a, type: "uint32" },
            energyYesterday: #{ id: 0x700b, type: "uint32" },
            localFastSceneConfiguration: #{ id: 0x7016, type: "array", write: true },
            outputEnergyToday: #{ id: 0x7018, type: "uint32" },
            outputEnergyMonth: #{ id: 0x7019, type: "uint32" },
            dailyRunTime: #{ id: 0x701c, type: "uint32" },
            totalRunTime: #{ id: 0x701d, type: "uint32" },
            totalEnergyConsumption: #{ id: 0x701e, type: "uint32" },
            totalOutputEnergyConsumption: #{ id: 0x701f, type: "uint32" },
            voltageFrequency: #{ id: 0x7029, type: "uint32" },
        }, #{
            commands: #{ protocolData: #{ id: 0x01, parameters: [#{ name: "data", type: "list_uint8" }] } },
        }),
        on_off(#{ power_on_behavior: true, skip_duplicate_transaction: true, configure_reporting: true }),
        binary(#{
            name: "network_indicator",
            cluster: "customClusterEwelink",
            attribute: "networkLed",
            description: "Turn the blue network status indicator on or off.",
            entity_category: "config",
            value_off: [false, 0],
            value_on: [true, 1],
        }),
        binary(#{
            name: "turbo_mode",
            cluster: "customClusterEwelink",
            attribute: "radioPower",
            description: "Boost Zigbee radio transmit power to improve range.",
            entity_category: "config",
            value_off: [false, 0x09],
            value_on: [true, 0x14],
        }),
        sonoff::inching_control_set(#{ max_time: 86399.5 }),
        binary(#{
            name: "delayed_power_on_state",
            cluster: "customClusterEwelink",
            attribute: "delayedPowerOnState",
            description: "Restore the plug output after the configured power-on delay.",
            entity_category: "config",
            value_off: [false, 0],
            value_on: [true, 1],
        }),
        numeric(#{
            name: "delayed_power_on_time",
            cluster: "customClusterEwelink",
            attribute: "delayedPowerOnTime",
            description: "Delay before the plug output is restored after power returns.",
            entity_category: "config",
            unit: "s",
            scale: 2,
            value_min: 0.5,
            value_max: 3599.5,
            value_step: 0.5,
        }),
        sonoff::external_switch_trigger_mode(),
        sonoff::detach_relay_mode_control(1),
        sonoff::detach_relay_action_event(),
        without_from_zigbee(numeric(#{
            name: "power",
            cluster: "customClusterEwelink",
            attribute: "acCurrentPowerValue",
            description: "Power used by the connected load.",
            unit: "W",
            access: "STATE_GET",
        })),
        extend(#{ from_zigbee: [local::fz_power()] }),
        without_from_zigbee(numeric(#{
            name: "current",
            cluster: "customClusterEwelink",
            attribute: "acCurrentCurrentValue",
            description: "Current drawn by the connected load.",
            unit: "A",
            access: "STATE_GET",
        })),
        extend(#{ from_zigbee: [local::fz_current()] }),
        measurement("voltage", (), "acCurrentVoltageValue", "Supply voltage measured by the plug.", "V", 1000),
        measurement("frequency", "Frequency", "voltageFrequency", "Power frequency.", "Hz", 100),
        numeric(#{
            name: "today_runtime",
            label: "Today runtime",
            cluster: "customClusterEwelink",
            attribute: "dailyRunTime",
            description: "Accumulated runtime today.",
            unit: "h",
            scale: 3600,
            precision: 2,
            access: "STATE_GET",
        }),
        numeric(#{
            name: "lifetime",
            label: "Lifetime",
            cluster: "customClusterEwelink",
            attribute: "totalRunTime",
            description: "Total accumulated runtime.",
            unit: "h",
            scale: 3600,
            precision: 2,
            access: "STATE_GET",
        }),
        measurement("energy_today", (), "energyToday", "Energy used today by the connected load.", "kWh", 1000),
        measurement("output_energy_today", "Export energy today", "outputEnergyToday", "Energy fed back today through the plug.", "kWh", 1000),
        measurement("energy_month", "Energy this month", "energyMonth", "Energy used this month by the connected load.", "kWh", 1000),
        measurement("output_energy_month", "Export energy this month", "outputEnergyMonth", "Energy fed back this month through the plug.", "kWh", 1000),
        measurement("total_energy", (), "totalEnergyConsumption", "Total energy used by the connected load.", "kWh", 1000),
        measurement("total_output_energy", "Total export energy", "totalOutputEnergyConsumption", "Total energy fed back through the plug.", "kWh", 1000),
        sonoff::fault_code_mini_zb1gsp(#{ has_switch: true }),
        sonoff::local_fast_scene_configuration(#{ has_switch: true }),
    ],
    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("customClusterEwelink", #{ endpoint: 1 }),
        zcl::read("customClusterEwelink", ["faultCode"], #{ endpoint: 1 }),
    ],
});
