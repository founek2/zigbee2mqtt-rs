// OWON PC321 — 3-Phase clamp power meter
// Port of the zigbee-herdsman-converters definition (src/devices/owon.ts, "PC321").

import "local";

device(#{
    zigbee_model: ["PC321"],
    model: "PC321",
    vendor: "OWON",
    description: "3-Phase clamp power meter",
    publish_duplicate_transaction: true,

    exposes: [
        e::current(),
        e::power(),
        e::numeric("power_reactive", access::STATE).with_unit("VAR").with_description("Instantaneous measured reactive power"),
        e::energy(),
        e::numeric("reactive_energy", access::STATE).with_unit("kVArh").with_description("Reactive energy for all phase"),
        e::numeric("voltage_l1", access::STATE).with_unit("V").with_description("Phase 1 voltage"),
        e::numeric("voltage_l2", access::STATE).with_unit("V").with_description("Phase 2 voltage"),
        e::numeric("voltage_l3", access::STATE).with_unit("V").with_description("Phase 3 voltage"),
        e::numeric("current_l1", access::STATE).with_unit("A").with_description("Phase 1 current"),
        e::numeric("current_l2", access::STATE).with_unit("A").with_description("Phase 2 current"),
        e::numeric("current_l3", access::STATE).with_unit("A").with_description("Phase 3 current"),
        e::numeric("energy_l1", access::STATE).with_unit("kWh").with_description("Phase 1 energy"),
        e::numeric("energy_l2", access::STATE).with_unit("kWh").with_description("Phase 2 energy"),
        e::numeric("energy_l3", access::STATE).with_unit("kWh").with_description("Phase 3 energy"),
        e::numeric("reactive_energy_l1", access::STATE).with_unit("kVArh").with_description("Phase 1 reactive energy"),
        e::numeric("reactive_energy_l2", access::STATE).with_unit("kVArh").with_description("Phase 2 reactive energy"),
        e::numeric("reactive_energy_l3", access::STATE).with_unit("kVArh").with_description("Phase 3 reactive energy"),
        e::numeric("power_l1", access::STATE).with_unit("W").with_description("Phase 1 power"),
        e::numeric("power_l2", access::STATE).with_unit("W").with_description("Phase 2 power"),
        e::numeric("power_l3", access::STATE).with_unit("W").with_description("Phase 3 power"),
        e::numeric("reactive_power_l1", access::STATE).with_unit("VAr").with_description("Phase 1 reactive power"),
        e::numeric("reactive_power_l2", access::STATE).with_unit("VAr").with_description("Phase 2 reactive power"),
        e::numeric("reactive_power_l3", access::STATE).with_unit("VAr").with_description("Phase 3 reactive power"),
        e::numeric("power_factor_l1", access::STATE).with_unit("%").with_description("Phase 1 power factor"),
        e::numeric("power_factor_l2", access::STATE).with_unit("%").with_description("Phase 2 power factor"),
        e::numeric("power_factor_l3", access::STATE).with_unit("%").with_description("Phase 3 power factor"),
        e::enum_("clear_metering", access::SET, ["clear"]).with_description("Clear measurement data"),
    ],

    from_zigbee: [fz::metering(), local::fz_pc321_metering()],
    to_zigbee: [#{ key: ["clear_metering"], convert_set: |key, value, meta| #{ actions: [zcl::command("owonClearMetering", "owonClearMeasurementData", #{}, #{ disable_default_response: true })] } }],

    extend: [
        custom_cluster("owonClearMetering", 65504, #{  }, #{ manufacturer_code: 4412, commands: #{ "owonClearMeasurementData": #{ id: 0, parameters: [] } } }),
        custom_cluster("seMetering", 1794, #{ "owonL1PhasePower": #{ id: 8192, type: 42, manufacturer_code: 4412, write: true, min: -8388608, max: 8388607 }, "owonL2PhasePower": #{ id: 8193, type: 42, manufacturer_code: 4412, write: true, min: -8388608, max: 8388607 }, "owonL3PhasePower": #{ id: 8194, type: 42, manufacturer_code: 4412, write: true, min: -8388608, max: 8388607 }, "owonL1PhaseReactivePower": #{ id: 8448, type: 42, manufacturer_code: 4412, write: true, min: -8388608, max: 8388607 }, "owonL2PhaseReactivePower": #{ id: 8449, type: 42, manufacturer_code: 4412, write: true, min: -8388608, max: 8388607 }, "owonL3PhaseReactivePower": #{ id: 8450, type: 42, manufacturer_code: 4412, write: true, min: -8388608, max: 8388607 }, "owonReactivePowerSum": #{ id: 8451, type: 42, manufacturer_code: 4412, write: true, min: -8388608, max: 8388607 }, "owonL1PhaseVoltage": #{ id: 12288, type: 34, manufacturer_code: 4412, write: true, max: 16777215 }, "owonL2PhaseVoltage": #{ id: 12289, type: 34, manufacturer_code: 4412, write: true, max: 16777215 }, "owonL3PhaseVoltage": #{ id: 12290, type: 34, manufacturer_code: 4412, write: true, max: 16777215 }, "owonL1PhaseCurrent": #{ id: 12544, type: 34, manufacturer_code: 4412, write: true, max: 16777215 }, "owonL2PhaseCurrent": #{ id: 12545, type: 34, manufacturer_code: 4412, write: true, max: 16777215 }, "owonL3PhaseCurrent": #{ id: 12546, type: 34, manufacturer_code: 4412, write: true, max: 16777215 }, "owonCurrentSum": #{ id: 12547, type: 34, manufacturer_code: 4412, write: true, max: 16777215 }, "owonLeakageCurrent": #{ id: 12548, type: 34, manufacturer_code: 4412, write: true, max: 16777215 }, "owonL1Energy": #{ id: 16384, type: 37, manufacturer_code: 4412, write: true, max: 281474976710655 }, "owonL2Energy": #{ id: 16385, type: 37, manufacturer_code: 4412, write: true, max: 281474976710655 }, "owonL3Energy": #{ id: 16386, type: 37, manufacturer_code: 4412, write: true, max: 281474976710655 }, "owonL1ReactiveEnergy": #{ id: 16640, type: 37, manufacturer_code: 4412, write: true, max: 281474976710655 }, "owonL2ReactiveEnergy": #{ id: 16641, type: 37, manufacturer_code: 4412, write: true, max: 281474976710655 }, "owonL3ReactiveEnergy": #{ id: 16642, type: 37, manufacturer_code: 4412, write: true, max: 281474976710655 }, "owonReactiveEnergySum": #{ id: 16643, type: 37, manufacturer_code: 4412, write: true, max: 281474976710655 }, "owonL1PowerFactor": #{ id: 16644, type: 40, manufacturer_code: 4412, write: true, min: -128, max: 127 }, "owonL2PowerFactor": #{ id: 16645, type: 40, manufacturer_code: 4412, write: true, min: -128, max: 127 }, "owonL3PowerFactor": #{ id: 16646, type: 40, manufacturer_code: 4412, write: true, min: -128, max: 127 }, "owonFrequency": #{ id: 20485, type: 32, manufacturer_code: 4412, write: true, max: 255 }, "owonReportMap": #{ id: 4096, type: 24, manufacturer_code: 4412, write: true }, "owonLastHistoricalRecordTime": #{ id: 20480, type: 35, manufacturer_code: 4412, write: true, max: 4294967295 }, "owonOldestHistoricalRecordTime": #{ id: 20481, type: 35, manufacturer_code: 4412, write: true, max: 4294967295 }, "owonMinimumReportCycle": #{ id: 20482, type: 35, manufacturer_code: 4412, write: true, max: 4294967295 }, "owonMaximumReportCycle": #{ id: 20483, type: 35, manufacturer_code: 4412, write: true, max: 4294967295 }, "owonSentHistoricalRecordState": #{ id: 20484, type: 32, manufacturer_code: 4412, write: true, max: 255 }, "owonAccumulativeEnergyThreshold": #{ id: 20486, type: 32, manufacturer_code: 4412, write: true, max: 255 }, "owonReportMode": #{ id: 20487, type: 32, manufacturer_code: 4412, write: true, max: 255 }, "owonPercentChangeInPower": #{ id: 20488, type: 32, manufacturer_code: 4412, write: true, max: 255 } }, #{ commands: #{ "owonGetHistoryRecord": #{ id: 32, parameters: [] }, "owonStopSendingHistoricalRecord": #{ id: 33, parameters: [] } }, commands_response: #{ "owonGetHistoryRecordRsp": #{ id: 32, parameters: [] } } }),
        numeric(#{ name: "min_report_cycle", cluster: "seMetering", attribute: #{ id: 20482, type: 35 }, description: "Shortest gap the meter leaves between two reports, which bounds how soon a load change can surface.", unit: "s", value_min: 1, value_max: 3600, entity_category: "config", reporting: false, manufacturer_code: 4412 }),
        numeric(#{ name: "max_report_cycle", cluster: "seMetering", attribute: #{ id: 20483, type: 35 }, description: "Longest the meter waits before reporting an unchanged measurement.", unit: "s", value_min: 1, value_max: 3600, entity_category: "config", reporting: false, manufacturer_code: 4412 }),
        numeric(#{ name: "percent_change_in_power", cluster: "seMetering", attribute: #{ id: 20488, type: 32 }, description: "Power change that makes the meter report before the maximum cycle elapses. Raising it delays load changes.", unit: "%", value_min: 1, value_max: 100, entity_category: "config", reporting: false, manufacturer_code: 4412 }),
    ],

    configure: [
        zcl::bind("seMetering", #{ endpoint: 1 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 1 }),
        zcl::set_power_source_when_unknown("Mains (single phase)"),
    ],
});
