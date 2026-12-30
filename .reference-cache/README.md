# Local reference cache

This directory holds local reference materials for emulator development. Its
contents are gitignored, except for this README. Consult the cache before
fetching reference material again, and keep other materials that may be useful
later here as well. Put each source in its own directory and record its origin,
revision or retrieval date, and applicable license alongside it.

## AccuracyCoin

The `accuracycoin/` directory contains the assembly source, upstream README,
and license from [100thCoin/AccuracyCoin](https://github.com/100thCoin/AccuracyCoin),
at commit `725a87f04f9162a46c665d032056f3b1858281cb`. These files are local
reference copies, not part of this repository, and are subject to the upstream
license.

To restore the cache from the repository root:

```sh
mkdir -p .reference-cache/accuracycoin
(
  for file in AccuracyCoin.asm README.md LICENSE; do
    curl --fail --location --output ".reference-cache/accuracycoin/$file" \
      "https://raw.githubusercontent.com/100thCoin/AccuracyCoin/725a87f04f9162a46c665d032056f3b1858281cb/$file" || exit 1
  done
)
```

To update the reference to another upstream revision, update the commit above
and in the commands, then download all three files from that same revision.
