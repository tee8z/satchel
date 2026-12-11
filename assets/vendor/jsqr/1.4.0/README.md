# jsQR 1.4.0

`jsQR.js` is `dist/jsQR.js` from the npm package `jsqr@1.4.0` (Apache-2.0),
unmodified. The server embeds it with `include_bytes!` and serves it at a
content-hashed URL. `assets/app.js` loads it on demand only when the user opens
the QR scanner in a browser without `BarcodeDetector` (such as Safari on iOS or
Firefox).

- Tarball: https://registry.npmjs.org/jsqr/-/jsqr-1.4.0.tgz
  (`sha512-dxLob7q65Xg2DvstYkRpkYtmKm2sPJ9oFhrhmudT1dZvNFFTlroai3AWSpLey/w5vMcLBXRgOJsbXpdN9HzU/A==`)
- `jsQR.js`: `sha384-b5Ya4Bq3qCyz39m2ISh+4DxjAIljdeFwK/BsXLuj9gugaNwAcj/ia15fxNZL9Nlx`

To check or replace it:

```sh
curl -sL "$(curl -s https://registry.npmjs.org/jsqr/1.4.0 | jq -r .dist.tarball)" | tar xz
openssl dgst -sha384 -binary package/dist/jsQR.js | openssl base64 -A
```
