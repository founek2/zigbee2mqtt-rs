// ELKO EKO01825 — PowerTag power sensor (Green Power)
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts,
// fzLocal.schneider_powertag, native: `schneider_electric::powertag()`). Its address also
// matches A9MEM1570's fingerprint; herdsman lists this definition first, as `elko/` sorts
// before `schneider_electric/` here. The acknowledgement a PowerTag asks for (rxAfterTx) is
// sent after the state is published; herdsman sends it before.

device(#{
    fingerprint: [#{ model_id: "GreenPower_254", ieee_addr: "^0x00000000e205567e$" }],
    model: "EKO01825",
    vendor: "ELKO",
    description: "PowerTag power sensor",
    white_label: [#{ vendor: "Schneider Electric", model: "A9MEM1570" }],
    extend: [schneider_electric::powertag()],
    exposes: [
        e::power(),
        e::power_apparent(),
        e::power_factor(),
        e::energy(),
        e::ac_frequency(),
        e::numeric("voltage_phase_ab", access::STATE).with_unit("V").with_description("Measured electrical potential value between phase L1 and L2"),
        e::numeric("voltage_phase_bc", access::STATE).with_unit("V").with_description("Measured electrical potential value between phase L2 and L3"),
        e::numeric("voltage_phase_ca", access::STATE).with_unit("V").with_description("Measured electrical potential value between phase L1 and L3"),
        e::numeric("current_phase_a", access::STATE).with_unit("A").with_description("Instantaneous measured electrical current on phase L1"),
        e::numeric("current_phase_b", access::STATE).with_unit("A").with_description("Instantaneous measured electrical current on phase L2"),
        e::numeric("current_phase_c", access::STATE).with_unit("A").with_description("Instantaneous measured electrical current on phase L3"),
    ],
});
