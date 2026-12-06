# Release workflow

- Treat each requested update after the initial release as one new release. Fetch tags, run `/usr/bin/python3 -B scripts/release.py`, then use its version for the app, tag, release and any requested local installation. The minor digit runs from 0 to 9 and rolls over to the next major. Never move an existing public tag.
- Keep both READMEs version-independent. Use matching localized demos with fictitious accounts. Keep later release notes bilingual and limited to changes since the preceding release.
- Run the engine, language and release-version tests. Verify the signed bundle and checksum. Publish only the public build and checksum. Exclude credentials, private network settings, account data and conversations.
