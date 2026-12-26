<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logo/banner-dark-theme.svg">
    <img src="logo/banner-light-theme.svg" alt="dbdcx" width="180">
  </picture>
</p>
<p align="center"><strong>BTS: U.S. Transportation</strong></p>

---

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. Airports, bridges, tunnels, rail lines, grade
crossings, stations, transit stops, truck parking and fatal crashes in the United States, from the National
Transportation Atlas Database of the Bureau of Transportation Statistics. [More](docs/bts.md).

```sql
SELECT * FROM bts_airports(ARRAY[-95.6, 29.6, -95.2, 29.9]) LIMIT 10
```

```sh
bazel build //:bts   # bazel-bin/bts.wasm
bazel test //...
```

`dbdcx.yaml` declares the extension. A tag `v<version>` publishes a signed release, with the workflow of the SDK.
