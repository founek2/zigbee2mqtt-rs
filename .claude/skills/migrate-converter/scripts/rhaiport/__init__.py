"""rhaiport: translates zigbee-herdsman-converters definitions to the Rhai scripts in devices/.

`js/dump.js` dumps herdsman's definitions (recorded extend calls, converter names, configure
sources); `translate` turns one dumped definition into a script or raises `Unsupported` with the
reason; the `commands` run it over many definitions and check the results. Run it as
`python3 -m rhaiport <command>` from the skill's `scripts/` directory (README.md lists the commands).
"""
