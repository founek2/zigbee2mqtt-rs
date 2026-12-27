// NodOn SEM-4-3-20 — 3CT Energy Meter
// Port of the zigbee-herdsman-converters definition (src/devices/nodon.ts, "SEM-4-3-20").

device(#{
    zigbee_model: ["SEM-4-3-20_70A", "SEM-4-3-20_120A"],
    model: "SEM-4-3-20",
    vendor: "NodOn",
    description: "3CT Energy Meter",
    ota: true,
    endpoints: #{ "default": 1 },

    exposes: [
        e::enum_("energy_reset", access::SET, ["reset"]).with_description("Reset all energy counters to 0").with_category("config"),
        e::power_factor().with_label("Power factor - Phase A"),
        e::numeric("power_factor_phase_b", access::STATE).with_label("Power factor - Phase B").with_description("Instantaneous measured power factor on phase B"),
        e::numeric("power_factor_phase_c", access::STATE).with_label("Power factor - Phase C").with_description("Instantaneous measured power factor on phase C"),
        e::power_reactive().with_label("Reactive power - Phase A"),
        e::numeric("power_reactive_phase_b", access::STATE).with_label("Reactive power - Phase B").with_unit("VAR").with_description("Instantaneous measured reactive power on phase B"),
        e::numeric("power_reactive_phase_c", access::STATE).with_label("Reactive power - Phase C").with_unit("VAR").with_description("Instantaneous measured reactive power on phase C"),
        e::power_apparent().with_label("Apparent power - Phase A"),
        e::numeric("power_apparent_phase_b", access::STATE).with_label("Apparent power - Phase B").with_unit("VA").with_description("Instantaneous measured apparent power on phase B"),
        e::numeric("power_apparent_phase_c", access::STATE).with_label("Apparent power - Phase C").with_unit("VA").with_description("Instantaneous measured apparent power on phase C"),
        e::numeric("total_active_power", access::STATE).with_unit("W").with_description("Total active power across all 3 phases"),
        e::numeric("total_reactive_power", access::STATE).with_unit("VAR").with_description("Total reactive power across all 3 phases"),
        e::numeric("total_apparent_power", access::STATE).with_unit("VA").with_description("Total apparent power across all 3 phases"),
        e::numeric("energy_tier_1", access::STATE).with_label("Consumed energy - Phase A").with_unit("kWh").with_description("Energy consumed by Phase A"),
        e::numeric("produced_energy_tier_1", access::STATE).with_label("Produced energy - Phase A").with_unit("kWh").with_description("Energy exported by Phase A"),
        e::numeric("energy_tier_2", access::STATE).with_label("Consumed energy - Phase B").with_unit("kWh").with_description("Energy consumed by Phase B"),
        e::numeric("produced_energy_tier_2", access::STATE).with_label("Produced energy - Phase B").with_unit("kWh").with_description("Energy exported by Phase B"),
        e::numeric("energy_tier_3", access::STATE).with_label("Consumed energy - Phase C").with_unit("kWh").with_description("Energy consumed by Phase C"),
        e::numeric("produced_energy_tier_3", access::STATE).with_label("Produced energy - Phase C").with_unit("kWh").with_description("Energy exported by Phase C"),
    ],

    from_zigbee: [
        // totalActivePower (0x0304), totalReactivePower (0x0305), totalApparentPower (0x0306) are not
        // handled by fz.electrical_measurement
        #{ cluster: "haElectricalMeasurement", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            let mult = cluster_attribute_value(msg, "haElectricalMeasurement", "acPowerMultiplier");
            let div = cluster_attribute_value(msg, "haElectricalMeasurement", "acPowerDivisor");
            let factor = if js_truthy(mult) && js_truthy(div) { mult * 1.0 / div } else { 1 };
            let payload = #{};
            for pair in [["totalActivePower", "total_active_power"], ["totalReactivePower", "total_reactive_power"], ["totalApparentPower", "total_apparent_power"]] {
                let v = msg.data[pair[0]];
                if v != () { payload[postfix_with_endpoint_name(pair[1], msg, meta)] = v * factor; }
            }
            payload
        } },
    ],
    to_zigbee: [
        // genBasic resetFactDefault resets all cluster attributes to factory defaults. Network
        // membership, bindings and configureReporting are not affected (ZCL spec).
        #{ key: ["energy_reset"], convert_set: |key, value, meta| #{
            actions: [zcl::command("genBasic", "resetFactDefault", #{})],
            state: #{},
        } },
    ],

    extend: [
        identify(),
        // the phases are labelled explicitly, Phase A too
        with_labels(electricity_meter(#{ three_phase: true, voltage: #{ min: 10, max: 3600, change: 100 }, current: #{ min: 10, max: 3600, change: 100 }, power: #{ min: 10, max: 3600, change: 250 }, ac_frequency: #{ min: 60, max: 3600, change: 10 }, produced_energy: #{ min: 300, max: 3600, change: 100 }, energy: #{ min: 300, max: 3600, change: 100 } }), #{
            voltage: "Voltage - Phase A",
            current: "Current - Phase A",
            power: "Active power - Phase A",
            voltage_phase_b: "Voltage - Phase B",
            current_phase_b: "Current - Phase B",
            power_phase_b: "Active power - Phase B",
            voltage_phase_c: "Voltage - Phase C",
            current_phase_c: "Current - Phase C",
            power_phase_c: "Active power - Phase C",
            energy: "Total consumed energy",
            produced_energy: "Total produced energy",
        }),
    ],

    configure: [
        // m.setupAttributes: a bind, reportings and reads (allowed to fail) in chunks of 4
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", [#{ attribute: "reactivePower", min: 10, max: 3600, change: 250 }, #{ attribute: "reactivePowerPhB", min: 10, max: 3600, change: 250 }, #{ attribute: "reactivePowerPhC", min: 10, max: 3600, change: 250 }, #{ attribute: "apparentPower", min: 10, max: 3600, change: 250 }], #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", [#{ attribute: "apparentPowerPhB", min: 10, max: 3600, change: 250 }, #{ attribute: "apparentPowerPhC", min: 10, max: 3600, change: 250 }, #{ attribute: "powerFactor", min: 60, max: 3600, change: 20 }, #{ attribute: "powerFactorPhB", min: 60, max: 3600, change: 20 }], #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", [#{ attribute: "powerFactorPhC", min: 60, max: 3600, change: 20 }, #{ attribute: "totalActivePower", min: 10, max: 3600, change: 250 }, #{ attribute: "totalReactivePower", min: 10, max: 3600, change: 250 }, #{ attribute: "totalApparentPower", min: 10, max: 3600, change: 250 }], #{ endpoint: 1 }),
        zcl::optional(zcl::read("haElectricalMeasurement", ["reactivePower", "reactivePowerPhB", "reactivePowerPhC", "apparentPower"], #{ endpoint: 1 })),
        zcl::optional(zcl::read("haElectricalMeasurement", ["apparentPowerPhB", "apparentPowerPhC", "powerFactor", "powerFactorPhB"], #{ endpoint: 1 })),
        zcl::optional(zcl::read("haElectricalMeasurement", ["powerFactorPhC", "totalActivePower", "totalReactivePower", "totalApparentPower"], #{ endpoint: 1 })),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::report("seMetering", [#{ attribute: "currentTier1SummDelivered", min: 300, max: 3600, change: 100 }, #{ attribute: "currentTier1SummReceived", min: 300, max: 3600, change: 100 }, #{ attribute: "currentTier2SummDelivered", min: 300, max: 3600, change: 100 }, #{ attribute: "currentTier2SummReceived", min: 300, max: 3600, change: 100 }], #{ endpoint: 1 }),
        zcl::report("seMetering", [#{ attribute: "currentTier3SummDelivered", min: 300, max: 3600, change: 100 }, #{ attribute: "currentTier3SummReceived", min: 300, max: 3600, change: 100 }], #{ endpoint: 1 }),
        zcl::optional(zcl::read("seMetering", ["currentTier1SummDelivered", "currentTier1SummReceived", "currentTier2SummDelivered", "currentTier2SummReceived"], #{ endpoint: 1 })),
        zcl::optional(zcl::read("seMetering", ["currentTier3SummDelivered", "currentTier3SummReceived"], #{ endpoint: 1 })),
    ],
});
