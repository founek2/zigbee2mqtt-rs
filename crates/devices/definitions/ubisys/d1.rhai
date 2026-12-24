// Ubisys D1 — Universal dimmer D1
// Port of the zigbee-herdsman-converters definition (src/devices/ubisys.ts, "D1").

import "local";

device(#{
    zigbee_model: ["D1 (5503)", "D1-R (5603)"],
    model: "D1",
    vendor: "Ubisys",
    description: "Universal dimmer D1",
    ota: true,

    exposes: [
        e::action(["toggle_s1", "toggle_s2", "on_s1", "on_s2", "off_s1", "off_s2", "recall_*_s1", "recal_*_s2",
                   "brightness_move_up_s1", "brightness_move_up_s2", "brightness_move_down_s1",
                   "brightness_move_down_s2", "brightness_stop_s1", "brightness_stop_s2"]),
        e::light().with_brightness(),
        e::composite("level_config", "level_config", access::ALL)
            .with_feature(e::numeric("on_off_transition_time", access::ALL)
                .with_description("Specifies the amount of time, in units of 0.1 seconds, which will be used during a transition to either the on or off state, when an on/off/toggle command of the on/off cluster is used to turn the light on or off"))
            .with_feature(e::numeric("on_level", access::ALL).with_value_min(1).with_value_max(254)
                .with_preset("previous", 255, "Use previous value")
                .with_description("Specifies the level that shall be applied, when an on/toggle command causes the light to turn on."))
            .with_feature(e::binary("execute_if_off", access::ALL, true, false)
                .with_description("Defines if you can send a brightness change without to turn on the light"))
            .with_feature(e::numeric("current_level_startup", access::ALL).with_value_min(1).with_value_max(254)
                .with_preset("previous", 255, "Use previous value")
                .with_description("Specifies the initial level to be applied after the device is supplied with power")),
        e::power().with_access(access::STATE_GET),
        e::energy().with_access(access::STATE_GET),
        e::numeric("ballast_minimum_level", access::ALL).with_value_min(1).with_value_max(254)
            .with_description("Specifies the minimum light output of the ballast"),
        e::numeric("ballast_maximum_level", access::ALL).with_value_min(1).with_value_max(254)
            .with_description("Specifies the maximum light output of the ballast"),
        e::numeric("minimum_on_level", access::ALL).with_value_min(0).with_value_max(255)
            .with_description("Specifies the minimum level that shall be applied, when an on/toggle command causes the light to turn on. When this attribute is set to the invalid value (255) this feature is disabled and standard rules apply: The light will either return to the previously active level (before it was turned off) if the OnLevel attribute is set to the invalid value (255/previous); or to the specified value of the OnLevel attribute if this value is in the range 0…254. Otherwise, if the MinimumOnLevel is in the range 0…254, the light will be set to the the previously active level (before it was turned off), or the value specified here, whichever is the larger value. For example, if the previous level was 30 and the MinimumOnLevel was 40 then the light would turn on and move to level 40. Conversely, if the previous level was 50, and the MinimumOnLevel was 40, then the light would turn on and move to level 50."),
        e::binary("capabilities_forward_phase_control", access::ALL, true, false).with_description("The dimmer supports AC forward phase control."),
        e::binary("capabilities_reverse_phase_control", access::ALL, true, false).with_description("The dimmer supports AC reverse phase control."),
        e::binary("capabilities_reactance_discriminator", access::ALL, true, false)
            .with_description("The dimmer is capable of measuring the reactanceto distinguish inductive and capacitive loads."),
        e::binary("capabilities_configurable_curve", access::ALL, true, false)
            .with_description("The dimmer is capable of replacing the built-in, default dimming curve."),
        e::binary("capabilities_overload_detection", access::ALL, true, false)
            .with_description("The dimmer is capable of detecting an output overload and shutting the output off."),
        e::binary("status_forward_phase_control", access::ALL, true, false)
            .with_description("The dimmer is currently operating in AC forward phase control mode."),
        e::binary("status_reverse_phase_control", access::ALL, true, false)
            .with_description("The dimmer is currently operating in AC reverse phase control mode."),
        e::binary("status_overload", access::ALL, true, false)
            .with_description("The output is currently turned off, because the dimmer has detected an overload."),
        e::binary("status_capacitive_load", access::ALL, true, false)
            .with_description("The dimmer's reactance discriminator had detected a capacitive load."),
        e::binary("status_inductive_load", access::ALL, true, false)
            .with_description("The dimmer's reactance discriminator had detected an inductive load."),
        e::enum_("mode_phase_control", access::ALL, ["automatic", "forward", "reverse"]).with_description("Configures the dimming technique."),
    ],

    from_zigbee: [fz::on_off(), fz::brightness(), fz::metering(), fz::command_toggle(), fz::command_on(),
                  fz::command_off(), fz::command_recall(), fz::command_move(), fz::command_stop(),
                  fz::lighting_ballast_configuration(), fz::level_config(), local::fz_dimmer_setup(),
                  local::fz_minimum_on_level(), local::fz_configure_device_setup()],
    to_zigbee: [tz::light_onoff_brightness(), tz::ballast_config(), tz::level_config(), local::tz_dimmer_setup(),
                local::tz_minimum_on_level(), local::tz_configure_device_setup(), tz::ignore("transition"),
                tz::light_brightness_move(), tz::light_brightness_step(), tz::metering_power(),
                tz::currentsummdelivered()],
    endpoints: [["default", 1], ["s1", 2], ["s2", 3]],
    multi_endpoint: true,
    multi_endpoint_skip: ["state", "brightness", "power", "energy"],

    extend: [
        local::device_setup_cluster(),
        local::dimmer_setup_cluster(),
        local::level_ctrl_cluster(),
        local::poll_current_summ_delivered(4),
        identify(#{ endpoint_names: ["default"] }),
    ],

    configure: local::configure_metering(4),

    // The input's genOnOff and genLevelCtrl are bound to endpoint 1 when factory fresh
    // (technical reference, sections 7.3.4 and 7.3.5): record those bindings
    on_event: local::default_bindings([[2, "genOnOff", 1], [2, "genLevelCtrl", 1]]),
});
