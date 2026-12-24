# Security policy

## Supported versions

Security fixes are intended for the latest source on the default branch and the latest published release. Older releases may not receive fixes; upgrade to the latest release where possible.

## Reporting a vulnerability

Please do not disclose vulnerabilities in public issues, pull requests, or discussions.

Use GitHub's [private vulnerability reporting form](https://github.com/RohitNale/aegispq/security/advisories/new) to send a report to the maintainers. Include:

- Affected version, operating system, and relevant configuration.
- A concise description of the impact and the conditions needed to reproduce it.
- Reproduction steps or a proof of concept that does not expose real keys, credentials, or user data.
- Any suggested mitigation, if known.

If private vulnerability reporting is unavailable, contact the repository maintainer through the contact options on the [GitHub profile](https://github.com/RohitNale) and ask for a private disclosure channel. Do not include exploit details in the initial public contact.

The maintainers will acknowledge the report and coordinate a fix and disclosure timeline with the reporter. Please allow reasonable time for investigation and a release before public disclosure.

## Security scope and limitations

AegisPQ handles local SSH key metadata, host configuration, and encrypted vault data. It has not undergone a formal independent security audit. See the [security model](docs/03-architecture-and-concepts/security-model.md) for design claims and limitations. Please report suspected vulnerabilities even when uncertain whether they are in scope.
