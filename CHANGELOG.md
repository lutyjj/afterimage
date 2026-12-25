# Changelog

## [0.2.1](https://github.com/lutyjj/afterimage/compare/v0.2.0...v0.2.1) (2026-12-25)


### Bug Fixes

* **server:** send small responses without delay ([6f5fc7c](https://github.com/lutyjj/afterimage/commit/6f5fc7c1dbe838f008b615326eacabba2b69d7dc))

## [0.2.0](https://github.com/lutyjj/afterimage/compare/v0.1.6...v0.2.0) (2026-12-24)


### ⚠ BREAKING CHANGES

* **server:** Sign-in and access tokens moved out of the management API's document, and some of their paths and fields changed:
    * `GET /manage/auth` is `GET /manage/auth/options`
    * `GET /manage/account` is `GET /manage/auth/account`
    * `/manage/account/tokens` is `/manage/auth/tokens`
    * a token says `readOnly`, true or false, instead of `scope`
    * a token can no longer list tokens

### Features

* **server:** take sign-in and MCP from eyelet ([1d7a975](https://github.com/lutyjj/afterimage/commit/1d7a9751771d7457121f6a5f087f8d95daeee6aa))

## [0.1.6](https://github.com/lutyjj/afterimage/compare/v0.1.5...v0.1.6) (2026-12-24)


### Features

* let a template name a value before it gives it ([08f0429](https://github.com/lutyjj/afterimage/commit/08f04293eb9c08d96cf1b8d8092126a5d1d40fd4)), closes [#5](https://github.com/lutyjj/afterimage/issues/5)


### Bug Fixes

* **server:** keep the sources' problems when a drawing cannot resolve ([84b1548](https://github.com/lutyjj/afterimage/commit/84b1548532ad4e783fcfafdc4c79e6e6a1633b7b)), closes [#7](https://github.com/lutyjj/afterimage/issues/7)

## [0.1.5](https://github.com/lutyjj/afterimage/compare/v0.1.4...v0.1.5) (2026-12-19)


### Features

* draw other screens side by side in mashups ([32c0c96](https://github.com/lutyjj/afterimage/commit/32c0c961b7b83a98e719d0ee570c4f1546066178))
* **web:** edit a mashup's views and preview a screen at a view size ([3afb4fe](https://github.com/lutyjj/afterimage/commit/3afb4fe3aae0c4466f9d2dec74605af9d5575548))


### Bug Fixes

* answer NotFound for a missing screen before checking its mashup ([0a67d1a](https://github.com/lutyjj/afterimage/commit/0a67d1a6025efe6da9a9c15f8faab97b29bffb38))
* check a mashup's views in the transaction that saves it ([62f8502](https://github.com/lutyjj/afterimage/commit/62f8502176623202d943c23af5a55903b4cd0ec2))
* **telemetry:** publish display images past 10 KiB over MQTT ([5ebc9ea](https://github.com/lutyjj/afterimage/commit/5ebc9ea0e20f820e3be3e9e8b756671f546756b4))
* **web:** name a view's screen as the YAML wrote it ([546e335](https://github.com/lutyjj/afterimage/commit/546e335e91872cc298114ec1c21460e49c91321a))
* **web:** name a view's screen by what it is when the picker cannot offer it ([1ca1a7c](https://github.com/lutyjj/afterimage/commit/1ca1a7c686a18d2d378a69454527383d9a2f760a))
* **web:** pick a view's screen whatever the YAML lists, and reread mashups after a delete ([5dc6173](https://github.com/lutyjj/afterimage/commit/5dc6173b1d1c15878c4a18f58d6036a361e5dea9))

## [0.1.4](https://github.com/lutyjj/afterimage/compare/v0.1.3...v0.1.4) (2026-11-19)


### Bug Fixes

* **web:** bound the requests a dialog waits on, and keep it open when they fail ([fa6bc90](https://github.com/lutyjj/afterimage/commit/fa6bc90a651fc6f0fa661a49f9e74bfd3fca75de))
* **web:** end a dialog's wait with its request, and bound making a token ([e83a320](https://github.com/lutyjj/afterimage/commit/e83a3204f90ee08859d7ab227fde0e0c76337a73))
* **web:** end a firmware update's action on the card's edge ([db4931a](https://github.com/lutyjj/afterimage/commit/db4931a6c59539dbc3dc707bc25c4f09726838a7))
* **web:** end every form in a card with its actions at the line's end ([e832753](https://github.com/lutyjj/afterimage/commit/e832753c2974bd93dc0937247e90cb0db8ae89ea))
* **web:** fit a time's days and hours on a phone ([72b94f0](https://github.com/lutyjj/afterimage/commit/72b94f0941f68773293e8a40087984a7a39cb18c))
* **web:** give every picker and field in a card one width ([ae4bd65](https://github.com/lutyjj/afterimage/commit/ae4bd6569afa1f54458f97b76454bb1ff28342db))
* **web:** give the Showing picker the width the other pickers take ([4947ce9](https://github.com/lutyjj/afterimage/commit/4947ce9b547554ef443717fc121c819ca7ae75b0))
* **web:** keep "check-in" whole in a firmware update's steps ([b0513e8](https://github.com/lutyjj/afterimage/commit/b0513e8c6886f1ab161b28f13aa0b876f9f149a4))
* **web:** keep one layout in the new token dialog and step its body ([9160bc4](https://github.com/lutyjj/afterimage/commit/9160bc416c8fbd2a78b5c52c7288347c79987317))
* **web:** list a display's facts with linen's Facts ([2aa0aee](https://github.com/lutyjj/afterimage/commit/2aa0aee594a3a34b50dab05b25bdc9b1e99e3033))
* **web:** make the way back from a missing page a button ([57de31d](https://github.com/lutyjj/afterimage/commit/57de31d7e5fe577189308b5acda28c9a22fc6ed1))
* **web:** name every group inside a card in one voice ([17ad6e3](https://github.com/lutyjj/afterimage/commit/17ad6e3f3e3f39a9c2b193c65663f9488b138ef8))
* **web:** offer a new screen's starting points as option cards ([c0b0f14](https://github.com/lutyjj/afterimage/commit/c0b0f1471c0aabf6540785052bf9d0034dc2244c))
* **web:** pad the screen and playlist lists on the gutter, and fit them on a phone ([962da24](https://github.com/lutyjj/afterimage/commit/962da248c291bfc854f3e7a99d1d9f5fd0150008))
* **web:** refuse a claim code through the code's own field ([9664124](https://github.com/lutyjj/afterimage/commit/9664124a3e9c0cbd22cd132d34388f3576bea2bf))
* **web:** say a source's failure once and space the editor on 16 px ([e07c650](https://github.com/lutyjj/afterimage/commit/e07c6502525a70a0da5feccdb96a69d408d76497))
* **web:** say a token's reach and the administrator as states ([4d84ee9](https://github.com/lutyjj/afterimage/commit/4d84ee9f0d97ee51658c5dfefc2a39b08ce900ab))
* **web:** say every refusal and failure in a Notice ([2e0541c](https://github.com/lutyjj/afterimage/commit/2e0541cd134d9152c84b4480867ddf117c4e7073))
* **web:** show the server's and the deployment broker's settings as facts ([8e5eca5](https://github.com/lutyjj/afterimage/commit/8e5eca5e7ed5f61922bf2ef46b57b8f080271a44))
* **web:** stand a card's list rows in the card, with its adding action in the head ([cda7171](https://github.com/lutyjj/afterimage/commit/cda717145e93e5d5a1015266f5f4375cc9a2bad1))
* **web:** stand cards, fields and scroll boxes on linen's new rhythm ([934e509](https://github.com/lutyjj/afterimage/commit/934e50971dae0b3f8b2ca31dee6637d69b5540c8))
* **web:** stand the first display's steps as wide as every other card ([356f43f](https://github.com/lutyjj/afterimage/commit/356f43f27630fde8781f8f03c03db0564a7fab81))
* **web:** stand the sign-in panel on a dialog's steps ([087049e](https://github.com/lutyjj/afterimage/commit/087049e6b43607b7f8a9c168b736143a5a2bd10e))

## [0.1.3](https://github.com/lutyjj/afterimage/compare/v0.1.2...v0.1.3) (2026-11-15)


### Bug Fixes

* **server:** end a drawing's templates by its render deadline ([9989497](https://github.com/lutyjj/afterimage/commit/99894977f8adc25bfd4ce05e93a34739ecbd9cc2))
* **server:** give templates their two seconds after the sources answer ([d7abf28](https://github.com/lutyjj/afterimage/commit/d7abf28b5b7c4c52b5c0655b97b75af6d6da696d))
