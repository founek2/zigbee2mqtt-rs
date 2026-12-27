// Plugwise 106-03 — Tom thermostatic radiator valve
// Port of the zigbee-herdsman-converters definition (src/devices/plugwise.ts, "106-03").

import "local";

device(#{
    zigbee_model: ["106-03"],
    model: "106-03",
    vendor: "Plugwise",
    description: "Tom thermostatic radiator valve",

    exposes: [
        e::battery(),
        e::numeric("pi_heating_demand", access::STATE_GET).with_unit("%").with_description("Position of the valve (= demanded heat) where 0% is fully closed and 100% is fully open").with_value_min(0).with_value_max(100),
        e::numeric("local_temperature", access::STATE).with_unit("°C").with_description("Current temperature measured on the device"),
        e::numeric("valve_position", access::ALL).with_description("Directly control the radiator valve. The values range from 0 (valve closed) to 100 (valve fully open)").with_value_min(0).with_value_max(100),
        e::enum_("force", access::ALL, ["standard", "high", "very_high"]).with_description("How hard the motor pushes the valve. The closer to the boiler, the higher the force needed"),
        e::enum_("radio_strength", access::ALL, ["normal", "high"]).with_description("Transmits with higher power when range is not sufficient"),
        e::binary("calibrate_valve", access::STATE_SET, "calibrate", "idle").with_description("Calibrates valve on next wakeup"),
    ],

    from_zigbee: [fz::temperature(), fz::battery(), local::fz_thermostat()],
    to_zigbee: [tz::thermostat_pi_heating_demand(), local::tz_valve_position(), local::tz_push_force(), local::tz_radio_strength(), #{ key: ["calibrate_valve"], convert_set: |key, value, meta| #{ actions: [zcl::command("hvacThermostat", "plugwiseCalibrateValve", #{}, #{ src_endpoint: 11, disable_default_response: true })], state: #{ calibrate_valve: value } } }],

    extend: [
        custom_cluster("hvacThermostat", 513, #{ "plugwiseValvePosition": #{ id: 16385, type: 32, write: true }, "plugwiseCurrentHeatingSetpoint": #{ id: 16387, type: 41 }, "plugwiseTDiff": #{ id: 16392, type: 41 }, "plugwisePushForce": #{ id: 16402, type: 35, write: true }, "plugwiseRadioStrength": #{ id: 16404, type: 16, write: true }, "plugwiseExternalHeatDemand": #{ id: 61440, type: 33, manufacturer_code: 4466, write: true }, "plugwiseExternalHeatDemandTimeout": #{ id: 61441, type: 33, manufacturer_code: 4466, write: true }, "plugwiseBoilerWaterTemp": #{ id: 61442, type: 41, manufacturer_code: 4466 }, "plugwiseDhwTemp": #{ id: 61443, type: 41, manufacturer_code: 4466 }, "plugwiseReturnWaterTemp": #{ id: 61444, type: 41, manufacturer_code: 4466 }, "plugwiseApplicationFaultCode": #{ id: 61445, type: 24, manufacturer_code: 4466 }, "plugwiseOemFaultCode": #{ id: 61446, type: 32, manufacturer_code: 4466 }, "plugwiseMaxDhwSetpoint": #{ id: 61447, type: 41, manufacturer_code: 4466, write: true }, "plugwiseMaxBoilerSetpoint": #{ id: 61448, type: 41, manufacturer_code: 4466, write: true }, "plugwiseWeatherIcon": #{ id: 72, type: 48, manufacturer_code: 4466, write: true }, "plugwiseOutdoorTemp": #{ id: 80, type: 41, manufacturer_code: 4466, write: true }, "plugwisePreset": #{ id: 81, type: 48, manufacturer_code: 4466, write: true }, "plugwisePresetHomeHeatingSetpoint": #{ id: 82, type: 41, manufacturer_code: 4466, write: true }, "plugwisePresetHomeCoolingSetpoint": #{ id: 83, type: 41, manufacturer_code: 4466, write: true }, "plugwisePresetAsleepHeatingSetpoint": #{ id: 84, type: 41, manufacturer_code: 4466, write: true }, "plugwisePresetAsleepCoolingSetpoint": #{ id: 85, type: 41, manufacturer_code: 4466, write: true }, "plugwisePresetAwayHeatingSetpoint": #{ id: 86, type: 41, manufacturer_code: 4466, write: true }, "plugwisePresetAwayCoolingSetpoint": #{ id: 87, type: 41, manufacturer_code: 4466, write: true }, "plugwisePresetVacationHeatingSetpoint": #{ id: 88, type: 41, manufacturer_code: 4466, write: true }, "plugwisePresetVacationCoolingSetpoint": #{ id: 89, type: 41, manufacturer_code: 4466, write: true }, "plugwisePresetNoFrostHeatingSetpoint": #{ id: 96, type: 41, manufacturer_code: 4466, write: true }, "plugwisePresetNoFrostCoolingSetpoint": #{ id: 97, type: 41, manufacturer_code: 4466, write: true } }, #{ commands: #{ "plugwiseCalibrateValve": #{ id: 160, parameters: [] } } }),
    ],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
        reporting::thermostat_temperature(#{ endpoint: 1 }),
        reporting::thermostat_pi_heating_demand(#{ endpoint: 1 }),
    ],
});
