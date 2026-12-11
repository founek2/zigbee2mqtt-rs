// Schneider Electric A9MEM1570 — PowerTag power sensor (Green Power)
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts,
// fzLocal.schneider_powertag, native: `schneider_electric::powertag()`). The acknowledgement a
// PowerTag asks for (rxAfterTx) is sent after the state is published; herdsman sends it before.

device(#{
    fingerprint: [#{ model_id: "GreenPower_254", ieee_addr: "^0x00000000e.......$" }],
    model: "A9MEM1570",
    vendor: "Schneider Electric",
    description: "PowerTag power sensor",
    extend: [schneider_electric::powertag()],
    exposes: [
        e::power(),
        e::power_apparent(),
        e::numeric("power_phase_a", access::STATE).with_unit("W").with_description("Instantaneous measured power on phase A"),
        e::numeric("power_phase_b", access::STATE).with_unit("W").with_description("Instantaneous measured power on phase B"),
        e::numeric("power_phase_c", access::STATE).with_unit("W").with_description("Instantaneous measured power on phase C"),
        e::power_factor(),
        e::energy(),
        e::numeric("energy_phase_a", access::STATE).with_unit("kWh").with_description("Sum of consumed energy on phase A"),
        e::numeric("energy_phase_b", access::STATE).with_unit("kWh").with_description("Sum of consumed energy on phase B"),
        e::numeric("energy_phase_c", access::STATE).with_unit("kWh").with_description("Sum of consumed energy on phase C"),
        e::ac_frequency(),
        e::numeric("voltage_phase_a", access::STATE).with_unit("V").with_description("Measured electrical potential value on phase A"),
        e::numeric("voltage_phase_b", access::STATE).with_unit("V").with_description("Measured electrical potential value on phase B"),
        e::numeric("voltage_phase_c", access::STATE).with_unit("V").with_description("Measured electrical potential value on phase C"),
        e::numeric("voltage_phase_ab", access::STATE).with_unit("V").with_description("Measured electrical potential value between phase A and B"),
        e::numeric("voltage_phase_bc", access::STATE).with_unit("V").with_description("Measured electrical potential value between phase B and C"),
        e::numeric("voltage_phase_ca", access::STATE).with_unit("V").with_description("Measured electrical potential value between phase C and A"),
        e::numeric("current_phase_a", access::STATE).with_unit("A").with_description("Instantaneous measured electrical current on phase A"),
        e::numeric("current_phase_b", access::STATE).with_unit("A").with_description("Instantaneous measured electrical current on phase B"),
        e::numeric("current_phase_c", access::STATE).with_unit("A").with_description("Instantaneous measured electrical current on phase C"),
    ],
});
