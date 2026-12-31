# Changelog

## [2026.12.3] - 2026-12-31

### Bug Fixes

- do not remove the updater container on POST /sync (#238)([`2326c9d`](https://github.com/kondanta/shepherd/commit/2326c9d457a7256b98dc6ebcdae151cc26bfc152))


### Miscellaneous Chores

- **deps:** update rust crate serde_json to v1.0.158 (#243)([`79ed5ca`](https://github.com/kondanta/shepherd/commit/79ed5cad0d49966fba62fbac89410e09b0bca53d))

- **deps:** update rust crate reqwest to v0.13.6 (#242)([`48efd81`](https://github.com/kondanta/shepherd/commit/48efd8196ca681960a600a156737083472dfd9bd))

- **deps:** update lukemathwalker/cargo-chef:latest-rust-alpine docker digest to 87d3dc6 (#241)([`bd2db14`](https://github.com/kondanta/shepherd/commit/bd2db14e267505896dd55bccc924b63332fab161))

- **deps:** lock file maintenance (#240)([`77628d1`](https://github.com/kondanta/shepherd/commit/77628d1b29a66774376b0e89911343db6f688d97))

- **deps:** update rust crate tokio to v1.55.1 (#231)([`99740e4`](https://github.com/kondanta/shepherd/commit/99740e47a39cdfd3eec37cf9e4911a88f008a84f))


## [2026.12.2] - 2026-12-23

### Bug Fixes

- abort the self-update if the compose file no longer names the validated image (#237)([`4719127`](https://github.com/kondanta/shepherd/commit/47191270a3ad9b8b73b6c415229686fc28c41708))

- add update guard for boot (#233)([`46422ad`](https://github.com/kondanta/shepherd/commit/46422adffd723ba9d2d7ef411a143329ba05b0ed))


### Features

- retry a self-update that was written but never applied (#234)([`dd8bda5`](https://github.com/kondanta/shepherd/commit/dd8bda5610b4993351c451b60ee656614ecea3e4))


### Miscellaneous Chores

- **deps:** update lukemathwalker/cargo-chef:latest-rust-alpine docker digest to efb07d6 (#236)([`5138418`](https://github.com/kondanta/shepherd/commit/5138418fbde73e5c5e83b9abc444e3601c966afa))


## [2026.12.1] - 2026-12-21

### Bug Fixes

- **deps:** update rust crate axum-prometheus to 0.11.0 (#220)([`8e4ba2c`](https://github.com/kondanta/shepherd/commit/8e4ba2c576aed871ad432556c3e21f48b2fa2ce3))

- **deps:** update rust crate walkdir to v3 (#219)([`2814c1c`](https://github.com/kondanta/shepherd/commit/2814c1c1395c8d68e49f0616de60444e9fbd3f98))

- **deps:** update rust crate metrics to 0.25 (#211)([`b46145a`](https://github.com/kondanta/shepherd/commit/b46145a87db17f7f1d2278640da11b0bf0e4088e))

- **deps:** update rust crate axum-server to 0.9.0 (#197)([`6b537ba`](https://github.com/kondanta/shepherd/commit/6b537bab2ed5c33a7224b8e74cb222ad54552c09))


### Miscellaneous Chores

- **deps:** update lukemathwalker/cargo-chef:latest-rust-alpine docker digest to df0a8f5 (#230)([`3c5c85a`](https://github.com/kondanta/shepherd/commit/3c5c85a2ac50cc69f2befcd7ae3e07c6336b793e))

- **deps:** lock file maintenance (#232)([`96c3af1`](https://github.com/kondanta/shepherd/commit/96c3af1fc6d95767e8e23d6dd692b2db32c618d5))

- **deps:** update docker:cli docker digest to cc8dfc3 (#229)([`3502831`](https://github.com/kondanta/shepherd/commit/3502831580000fd8812fe9fa89e510539992a7a6))

- **deps:** update docker:cli docker digest to 4cf2253 (#228)([`a77257b`](https://github.com/kondanta/shepherd/commit/a77257b54f9a386cc8a580e329c3ac5eebe3986c))

- **deps:** update tokio-tracing monorepo (#227)([`b9f66db`](https://github.com/kondanta/shepherd/commit/b9f66db956a1f63499f6cda5cc365b4135ab9dbe))

- **deps:** update rust crate walkdir to v3.1.1 (#226)([`e03d514`](https://github.com/kondanta/shepherd/commit/e03d5142468428bf386f58d06d6644f64d1561c8))

- **deps:** update rust crate tokio to v1.54.2 (#225)([`b55af34`](https://github.com/kondanta/shepherd/commit/b55af343e00cc955d00a7ca9ae0a9f75f62d4c9e))

- **deps:** update lukemathwalker/cargo-chef:latest-rust-alpine docker digest to 8bca952 (#224)([`2e07457`](https://github.com/kondanta/shepherd/commit/2e07457d999688ddc0003e64eaaa0967bb511961))

- **deps:** update docker:cli docker digest to 7033d6e (#223)([`d707cc0`](https://github.com/kondanta/shepherd/commit/d707cc0b2e3dc39dfd153a3f9230631268226d17))

- **deps:** update rust crate serde to v1.0.230 (#221)([`6e2168d`](https://github.com/kondanta/shepherd/commit/6e2168d9a4b99e844a0387ee61ccddc0d45fca7e))

- **deps:** update rust crate walkdir to v3.1.0 (#222)([`b027ecc`](https://github.com/kondanta/shepherd/commit/b027eccf1407cfddaa50b2c5173a30a16eff3e2d))

- **deps:** update docker:cli docker digest to f65e9c5 (#218)([`34ab26e`](https://github.com/kondanta/shepherd/commit/34ab26e9d215698407afa848006d607c3a3f6ad3))

- **deps:** lock file maintenance (#217)([`6715bea`](https://github.com/kondanta/shepherd/commit/6715bea777465730b78f6c9eae0134364e160f55))

- **deps:** update rust crate serde_json to v1.0.157 (#216)([`da64a70`](https://github.com/kondanta/shepherd/commit/da64a70b48bbe61a789750a0c4a4f397aed779f4))

- **deps:** update rust crate which to v8.0.7 (#215)([`6698ddf`](https://github.com/kondanta/shepherd/commit/6698ddf0f3a56ef0c63c931652bab80278273e8d))

- **deps:** update rust crate metrics to v0.25.1 (#214)([`3f4f31c`](https://github.com/kondanta/shepherd/commit/3f4f31cd71d8a532edac39710bdd75fa63ea4866))

- **deps:** update lukemathwalker/cargo-chef:latest-rust-alpine docker digest to 3151329 (#213)([`30ef610`](https://github.com/kondanta/shepherd/commit/30ef610524f7cc33c6af7237b91c96e1bc20c2bd))

- **deps:** update docker:cli docker digest to 4e60c31 (#206)([`4342d15`](https://github.com/kondanta/shepherd/commit/4342d1592dd3185d2632c4c982f05f66f6746178))

- **deps:** update rust crate sha2 to v0.11.3 (#210)([`63bf2cf`](https://github.com/kondanta/shepherd/commit/63bf2cfb3eb8e5f3f226dcaa80bcbcbb35938b03))

- **deps:** update rust crate walkdir to v2.5.1 (#209)([`5335477`](https://github.com/kondanta/shepherd/commit/5335477f290b3fe0658ab4030ea1047579232942))

- **deps:** update docker/dockerfile:1 docker digest to 572cebb (#208)([`7b14adf`](https://github.com/kondanta/shepherd/commit/7b14adfc899df1a72c7b7a71d824bf26b82b2f38))

- **deps:** update rust crate clap to v4.6.10 (#207)([`eb99193`](https://github.com/kondanta/shepherd/commit/eb9919366ea114f2b60fdf677efe74a4e62e5770))

- **deps:** lock file maintenance (#205)([`5f231d1`](https://github.com/kondanta/shepherd/commit/5f231d1b6200dcffefc60b6d81bc2f0fa7507fb5))

- **deps:** update lukemathwalker/cargo-chef:latest-rust-alpine docker digest to 3dc65f9 (#204)([`3e4e60f`](https://github.com/kondanta/shepherd/commit/3e4e60fe2671e37de4571e6cfaa238fbc835479e))

- **deps:** update docker:cli docker digest to 5a7af0d (#203)([`4ef5f04`](https://github.com/kondanta/shepherd/commit/4ef5f04809fac0a867e5391621189287f29e6067))

- **deps:** update rust crate axum-server to v0.9.2 (#201)([`dec1919`](https://github.com/kondanta/shepherd/commit/dec191909bcc58b460b1047b92db22cce5ca3e99))

- **config:** migrate Renovate config (#202)([`a9c13e4`](https://github.com/kondanta/shepherd/commit/a9c13e4430ef07bc60eb87c817479ff71f757911))

- **deps:** update rust crate arc-swap to v1.9.5 (#200)([`ca7335b`](https://github.com/kondanta/shepherd/commit/ca7335bc5334b776a0de8cecbd4b31abb9effb48))

- **deps:** lock file maintenance (#199)([`c98ae16`](https://github.com/kondanta/shepherd/commit/c98ae160a181933bfa6e65a19674b7a5919de716))

- **deps:** update docker:cli docker digest to 2357639 (#196)([`0f91e67`](https://github.com/kondanta/shepherd/commit/0f91e6785d7cdf77a25fa3acfc4ea43b1f4f5426))

- **deps:** update rust crate arc-swap to v1.9.4 (#198)([`91e8059`](https://github.com/kondanta/shepherd/commit/91e80595fa4ea16827925891b30372ff06281751))

- **deps:** update lukemathwalker/cargo-chef:latest-rust-alpine docker digest to 000cac9 (#195)([`a7594de`](https://github.com/kondanta/shepherd/commit/a7594dec48791f4ac591048903d008c0c41590a4))

- **deps:** update docker:cli docker digest to 4d742ab (#194)([`443a5a7`](https://github.com/kondanta/shepherd/commit/443a5a7d85b14a7f07a9e674844424fd34caf066))

- **deps:** lock file maintenance (#192)([`73613b5`](https://github.com/kondanta/shepherd/commit/73613b5d92c1b3d890fea254dd111eb4be47d14b))

- update deps (#191)([`fa37237`](https://github.com/kondanta/shepherd/commit/fa37237ebeb62222f18748c8a8ac6d27ecc48496))

- pin version for zizmor (#189)([`a1b2f4b`](https://github.com/kondanta/shepherd/commit/a1b2f4b0e2e9de5ef1878f384b4db872992f3286))

- retire self-hosted runners([`c3c0874`](https://github.com/kondanta/shepherd/commit/c3c0874caa0e0003c4358d55185a9a18ebdf0451))

- **deps:** update lukemathwalker/cargo-chef:latest-rust-alpine docker digest to 2c27e67 (#188)([`4e53516`](https://github.com/kondanta/shepherd/commit/4e53516d46f09cf75e9e49da499483f5958126cd))

- **deps:** update docker:cli docker digest to 5e6baf6 (#187)([`e99f3f6`](https://github.com/kondanta/shepherd/commit/e99f3f61052bc3add14c351532c407cc043896c9))

- **deps:** lock file maintenance([`02fd349`](https://github.com/kondanta/shepherd/commit/02fd349cda8aa35686bd5ff537e68bd84ef3967e))

- **deps:** update rust crate tokio to v1.54.1 (#181)([`b621e8e`](https://github.com/kondanta/shepherd/commit/b621e8ef341f54650fa75aff5daacb197f18e0ab))

- update dependencies([`a559f6a`](https://github.com/kondanta/shepherd/commit/a559f6a3560f102a2a3f5de65cd5428286d558f5))

- **deps:** update rust crate arc-swap to v1.9.3 (#185)([`c2824a8`](https://github.com/kondanta/shepherd/commit/c2824a84676d0851a384a6d8785311f9a9c059c4))

- **deps:** update docker:cli docker digest to 6fae221 (#184)([`108fd8c`](https://github.com/kondanta/shepherd/commit/108fd8c38722ac065871c2df5504b0861a369045))

- **deps:** update lukemathwalker/cargo-chef:latest-rust-alpine docker digest to c48fa69 (#183)([`72c823e`](https://github.com/kondanta/shepherd/commit/72c823e7e2691defc692e498f1a5e9decf37602d))

- **deps:** update docker:cli docker digest to 1a4c7cb (#177)([`fae1aa6`](https://github.com/kondanta/shepherd/commit/fae1aa6eb94d13390bd47ac5cb0bd5335bc573da))

- **deps:** lock file maintenance (#176)([`079b465`](https://github.com/kondanta/shepherd/commit/079b4658fd4134972f7061dcc0fbb670cc262068))

- update deps (#182)([`2d787f0`](https://github.com/kondanta/shepherd/commit/2d787f0cd1f5e3e293df5518e094284f5b13c237))

- **deps:** update rust crate tokio to v1.53.2 (#175)([`6e97ebd`](https://github.com/kondanta/shepherd/commit/6e97ebd2ca46bfad819a7d215837ed712a86c596))

- **deps:** update lukemathwalker/cargo-chef:latest-rust-alpine docker digest to 62e724c (#174)([`f4be607`](https://github.com/kondanta/shepherd/commit/f4be6074b3233aa4cdf46595346ef2eb5fe3c624))

- **deps:** update docker:cli docker digest to b180511 (#172)([`272a3b1`](https://github.com/kondanta/shepherd/commit/272a3b1b84df909b9069f17b75704e9debf43421))

- **deps:** update docker/dockerfile:1 docker digest to 4edf897 (#170)([`590ae9b`](https://github.com/kondanta/shepherd/commit/590ae9bbdfc20d5e75a7d2bc35c6a0780480a216))


## [2026.9.1] - 2026-09-27

### Bug Fixes

- **deps:** update rust crate axum-tracing-opentelemetry to 0.39.0 (#151)([`01f5f1c`](https://github.com/kondanta/shepherd/commit/01f5f1c39288adfd09003833e78dcf965edf70e4))


### Miscellaneous Chores

- update deps([`796de20`](https://github.com/kondanta/shepherd/commit/796de2085ca8060487c2acb9082a92375b331d4b))

- **deps:** lock file maintenance (#166)([`43b9726`](https://github.com/kondanta/shepherd/commit/43b9726329ec027a45cb29306cbc8d9f0af0fa26))

- **deps:** update lukemathwalker/cargo-chef:latest-rust-alpine docker digest to 32e64f0 (#165)([`5ae1cea`](https://github.com/kondanta/shepherd/commit/5ae1ceaf69713ec15dba1f8da155d3c138fc9823))

- **deps:** update docker:cli docker digest to 018edbc (#163)([`24597e6`](https://github.com/kondanta/shepherd/commit/24597e64f21cd887afaa1bb236f4b792e55ab202))

- **deps:** update docker:cli docker digest to 9f36dfc (#162)([`8af6f87`](https://github.com/kondanta/shepherd/commit/8af6f87e1c2508942f11b06e2508bdd278fe72d5))

- **deps:** update rust crate clap to v4.6.7 (#161)([`e9b423f`](https://github.com/kondanta/shepherd/commit/e9b423fd6c71e0f3c0a08d2eb19c28f820794cfc))

- **deps:** lock file maintenance (#160)([`65222ab`](https://github.com/kondanta/shepherd/commit/65222ab59ae0f4583efaa8ad7351357174ba7db0))

- update deps([`e5897b2`](https://github.com/kondanta/shepherd/commit/e5897b210fdef3393c91d8347e222b3b41ea7261))

- **deps:** update lukemathwalker/cargo-chef:latest-rust-alpine docker digest to db36171 (#159)([`08851c3`](https://github.com/kondanta/shepherd/commit/08851c3088c179f4699c5c0ccc95ff8c57fda962))

- **deps:** update rust crate reqwest to v0.13.5 (#158)([`c80729e`](https://github.com/kondanta/shepherd/commit/c80729efae6663a9bec2f239286395a43b33d058))

- **deps:** lock file maintenance (#157)([`e50a0a2`](https://github.com/kondanta/shepherd/commit/e50a0a2224c37313abadedeca52af5cfaf30df85))

- **deps:** update docker:cli docker digest to eccaacf (#156)([`ac77e5e`](https://github.com/kondanta/shepherd/commit/ac77e5e4d23a187be025bfb74909bf41fb25e8d0))

- **deps:** update docker:cli docker digest to 3f47432 (#154)([`32ba970`](https://github.com/kondanta/shepherd/commit/32ba970d95710177ce89cd857ce53ef1b5ce9aed))

- **deps:** lock file maintenance (#152)([`8500295`](https://github.com/kondanta/shepherd/commit/8500295166cd8404c02e1db91655324d4bd761b6))

- **deps:** update rust crate which to v8.0.6 (#150)([`8f4c1b7`](https://github.com/kondanta/shepherd/commit/8f4c1b7a10e4551d26ec3a0f0bab9cfecf295707))

- **deps:** lock file maintenance (#149)([`25fe469`](https://github.com/kondanta/shepherd/commit/25fe469984ab2092b4d24f4352105cc39f2febdd))


## [2026.8.2] - 2026-08-23

### Bug Fixes

- **container:** when shepherd gets updated it causes race (#146)([`c778b61`](https://github.com/kondanta/shepherd/commit/c778b6155608e644e8f6f4d1d5a4f653e8d7663b))


## [2026.8.1] - 2026-08-22

### Bug Fixes

- **router:** deduplicate docker check (#142)([`13504b4`](https://github.com/kondanta/shepherd/commit/13504b45f4063e9308f903857ff880be4ba122fc))

- remove .yml check as shepherd solely supports .yaml extension (#140)([`1c2a18e`](https://github.com/kondanta/shepherd/commit/1c2a18e1b19bfc1795e5fd147a5713c06f505fbb))


### Code Refactoring

- remove redundant clone (#144)([`682f694`](https://github.com/kondanta/shepherd/commit/682f69481477fd48334f325fbe8585cf634af7a3))

- unify compose filter, share Arc<Config>, clean up webhook handler (#141)([`6b29bfc`](https://github.com/kondanta/shepherd/commit/6b29bfc8d57932d46acd203477c9e85fdbcae00d))


### Features

- introduce GitHubProvider trait (#143)([`50b8aee`](https://github.com/kondanta/shepherd/commit/50b8aee8591565123e13501ebafeb5e16cc1492f))

- introduce DockerExecutor trait (#139)([`4d76d16`](https://github.com/kondanta/shepherd/commit/4d76d1606f29cf0012aee22ead5c4c6db16d0bf5))


### Miscellaneous Chores

- **deps:** update lukemathwalker/cargo-chef:latest-rust-alpine docker digest to 917b051 (#138)([`5ecf75d`](https://github.com/kondanta/shepherd/commit/5ecf75d7cc1ed5c428d18c510db3e8bcb580a86e))

- **deps:** lock file maintenance (#137)([`38b888a`](https://github.com/kondanta/shepherd/commit/38b888a4b1ba9c1a9c3228b4b2303cbba932c131))

- **deps:** update dependencies (#136)([`acb439a`](https://github.com/kondanta/shepherd/commit/acb439a23bc65fbe7b351e8f62841a3d9d4a139a))

- **deps:** update docker/dockerfile:1 docker digest to ecfaec9 (#135)([`3239295`](https://github.com/kondanta/shepherd/commit/323929531862ef9c675a4f1525db69afb2e43a7f))

- **deps:** update lukemathwalker/cargo-chef:latest-rust-alpine docker digest to 980619e (#134)([`96def9b`](https://github.com/kondanta/shepherd/commit/96def9bb024559258ef81f8d299303b7154b31ae))

- **deps:** update rust crate eyre to v0.6.14 (#133)([`7caac2a`](https://github.com/kondanta/shepherd/commit/7caac2a9a964bd68052de7ddd9d0f2eb9cc0342f))

- **deps:** update docker:cli docker digest to 000bb62 (#132)([`4319982`](https://github.com/kondanta/shepherd/commit/4319982aac4b0bb7c2fd2321ab442f2ac174f4e8))

- **deps:** lock file maintenance (#131)([`03f9413`](https://github.com/kondanta/shepherd/commit/03f9413762ea248d3c4d609669cb75fa447d5f04))

- **deps:** update rust crate clap to v4.6.6 (#130)([`675244e`](https://github.com/kondanta/shepherd/commit/675244ec9e338d94a6f954f8e5f6b12faaa23fd1))

- **deps:** update docker:cli docker digest to 27a51d5 (#129)([`301265f`](https://github.com/kondanta/shepherd/commit/301265ffa74599137c75fd7a3e917dc72abc21df))

- **deps:** lock file maintenance (#127)([`d2b70f6`](https://github.com/kondanta/shepherd/commit/d2b70f6c186f9d4a4b4fccfa5e662488cc7cfbc1))

- **deps:** update docker:cli docker digest to 206ae9c (#126)([`b306dc0`](https://github.com/kondanta/shepherd/commit/b306dc041e6dd71e57047fe8963e60978273253c))

- **deps:** update rust crate clap to v4.6.5 (#125)([`e0c3d55`](https://github.com/kondanta/shepherd/commit/e0c3d552b9db02e0ca39bf6114f0a4c5c244dd92))

- **deps:** update rust crate axum-prometheus to v0.10.1 (#124)([`83797e5`](https://github.com/kondanta/shepherd/commit/83797e58f6b963a65043b6b2cfd7c4de3a50af67))

- **deps:** lock file maintenance (#123)([`256d1a9`](https://github.com/kondanta/shepherd/commit/256d1a9a74f9cb60ec27a71b6cb5719c5fd0288b))

- **deps:** update rust crate clap to v4.6.4 (#122)([`a119075`](https://github.com/kondanta/shepherd/commit/a119075bfc5a0a43cd0d2c9dd86ef064b06a674b))


## [2026.7.2] - 2026-07-20

### Bug Fixes

- **image:** include digest in ImageReference Display (#115)([`30864de`](https://github.com/kondanta/shepherd/commit/30864de80eedea4916c294f97e7309cbf991d32b))

- **github:** warn when get_commit_files hits GitHub's 300-file cap (#114)([`7f9d08a`](https://github.com/kondanta/shepherd/commit/7f9d08ac7f8c4f61e3a673ac6da483c0c8c7b75e))

- **routes:** spawn manual_deploy and return 202 Accepted (#113)([`da78957`](https://github.com/kondanta/shepherd/commit/da789578efa697c355ea1eaa0ec537b3f8e6f45b))

- **webhook:** filter compose file collection to Renovate-authored commits only (#112)([`ba616ff`](https://github.com/kondanta/shepherd/commit/ba616ff375956d38a80892b4b50455cfebf4f397))

- **config:** reject SERVICE_FILTER values that parse to zero service names (#111)([`36c1df4`](https://github.com/kondanta/shepherd/commit/36c1df41f66d9b3fe7bc6eff2bde1047bc8c1aa4))

- **docker:** add per-operation timeout to pull and compose-up commands (#110)([`8d25709`](https://github.com/kondanta/shepherd/commit/8d257094673ef2dedb89002184b40aa905926f71))

- **container:** timeout deploy semaphore acquisition after 5 minutes (#101)([`5bdde05`](https://github.com/kondanta/shepherd/commit/5bdde05a6164910606c2ceb7fb6d51f73d89b77d))

- **poller:** restrict YAML filter to compose/docker-compose.yaml (#100)([`0ae3ce0`](https://github.com/kondanta/shepherd/commit/0ae3ce0ba96fae6957e30bb5025dae2f880e30d2))

- **ci:** put security workflow in to workflows folder (#97)([`a0ae2ab`](https://github.com/kondanta/shepherd/commit/a0ae2ab3a5ada999cdf23f67f3e6bb00bd276eae))

- **ci:** release uses github changelog and it creates noise (#82)([`3264dc8`](https://github.com/kondanta/shepherd/commit/3264dc803738368bc3661572fc7984a92a62c320))


### Code Refactoring

- **ci:** pass version info to binary (#109)([`20c5d21`](https://github.com/kondanta/shepherd/commit/20c5d21687bf023629bcf5ff0cdf6e7f0854d69a))

- **walk:** use &str serde key lookup (#102)([`30b1673`](https://github.com/kondanta/shepherd/commit/30b167307e19857357942266d16ac6984939b709))


### Features

- trigger shepherd to do sync when it is started for the first time (#120)([`b0b5721`](https://github.com/kondanta/shepherd/commit/b0b572126c6d452cf1dda6b45b9f6f1ba60ba54c))

- **rennovate:** make rennovate track github actions (#98)([`d084337`](https://github.com/kondanta/shepherd/commit/d084337a617b91bd512f0a58091acc9f60267198))

- **ci:** add zizmor for githubaction permission control (#96)([`f203d44`](https://github.com/kondanta/shepherd/commit/f203d440565e7e5e0a3f67fc3a0d08efee0587a2))


### Miscellaneous Chores

- **deps:** update deps (#119)([`ba5bf87`](https://github.com/kondanta/shepherd/commit/ba5bf87678be5694108ee8be8ac26287835011de))

- **deps:** update rust crate tokio to v1.53.1 (#118)([`094a596`](https://github.com/kondanta/shepherd/commit/094a5969f3502687be425eb03acb43b25293aaa5))

- **deps:** update rust crate clap to v4.6.3 (#117)([`84d0c71`](https://github.com/kondanta/shepherd/commit/84d0c71bc9bf9da50ac60a551519b0ec0ca27b00))

- **deps:** update rust crate serde_json to v1.0.151 (#116)([`3062c7d`](https://github.com/kondanta/shepherd/commit/3062c7d93b42a9020e37a024ee27dd069ec713d2))

- **deps:** lock file maintenance (#108)([`c9affd0`](https://github.com/kondanta/shepherd/commit/c9affd0d59b8866520c8dcddc47f81e821095daf))

- ignore memory folder (#107)([`b8d402a`](https://github.com/kondanta/shepherd/commit/b8d402a39f2875ab02d94ef1693738ffb819029e))

- **deps:** update rust crate serde to v1.0.229 (#106)([`1155098`](https://github.com/kondanta/shepherd/commit/11550982efba02a4623457a0fe045a8812cd8a68))

- **deps:** pin rust crate tower to =0.5.3 (#104)([`8f1c004`](https://github.com/kondanta/shepherd/commit/8f1c0045d927bd4cb587e95580de3be5fdd0377f))

- **deps:** update docker:cli docker digest to be132a9 (#99)([`495141e`](https://github.com/kondanta/shepherd/commit/495141ecefbba630fd0120e8ca54ea78b08498ec))

- **deps:** update lukemathwalker/cargo-chef:latest-rust-alpine docker digest to ff60ee1 (#95)([`e3bae94`](https://github.com/kondanta/shepherd/commit/e3bae94664771d6af4a453c988ab8ced5d950885))

- **deps:** update rust crate tokio to v1.53.0 (#94)([`872f310`](https://github.com/kondanta/shepherd/commit/872f3102a01538e1dac0bc54851eae163788d086))

- **deps:** update deps (#93)([`1ebb905`](https://github.com/kondanta/shepherd/commit/1ebb9050a17ffa82dc7f722a94460cdbc18296e7))

- **deps:** update rust crate tokio to v1.52.4 (#92)([`2da2ba5`](https://github.com/kondanta/shepherd/commit/2da2ba532632a87b1cfb3f7f5222aba7ac8f222f))

- **deps:** update rust crate clap to v4.6.2 (#91)([`f8ce2c5`](https://github.com/kondanta/shepherd/commit/f8ce2c539a9f6db3cadd2ad4104447d7c9309f87))

- **deps:** update rust crate which to v8.0.5 (#90)([`1f984b4`](https://github.com/kondanta/shepherd/commit/1f984b4213c05b161c19772a85165f29e5ddf1bd))

- **deps:** lockfile maintenance (#89)([`4d29ef6`](https://github.com/kondanta/shepherd/commit/4d29ef67c8e8a6523232c827625eff3a3a670bc9))

- **deps:** lock file maintenance (#88)([`ab3e812`](https://github.com/kondanta/shepherd/commit/ab3e8120f0b3ab3f0727c8fa4b7ca96e61e052b8))

- **deps:** update lukemathwalker/cargo-chef:latest-rust-alpine docker digest to 249e813 (#87)([`375870a`](https://github.com/kondanta/shepherd/commit/375870a13e05e8a265dc23e46171734fb377dc19))

- **deps:** update deps (#86)([`891b8cb`](https://github.com/kondanta/shepherd/commit/891b8cb209d123a1316b2f2ff5aeef0082de233c))

- **deps:** lock file maintenance (#85)([`527a2c8`](https://github.com/kondanta/shepherd/commit/527a2c820b1a9e1aef617fc84fdc1a2c3dee3d7f))

- update dependencies (#84)([`dd77525`](https://github.com/kondanta/shepherd/commit/dd77525634a6970b6131d0d7f2ec419499d1360f))


## [2026.7.1] - 2026-07-01

### Bug Fixes

- git cliff (#77)([`c6c991e`](https://github.com/kondanta/shepherd/commit/c6c991e1e7836c0c73b38849eaaccbfd0523773b))

- use git-cliff binary (#76)([`f5c4cdc`](https://github.com/kondanta/shepherd/commit/f5c4cdc5c4a88306292b326a123e3a7b8a90ea82))

- generate body for release PR (#75)([`22bc69d`](https://github.com/kondanta/shepherd/commit/22bc69df8022b72031d2991ef8526b2f0fb5046e))

- log successful service update completion in update_service([`8d23580`](https://github.com/kondanta/shepherd/commit/8d23580928431c853d504435bc8aace571558664))

- run fmt([`4f83806`](https://github.com/kondanta/shepherd/commit/4f83806f37905be5edc2e7f89481d74683b18e75))

- validate GitHub API inputs to prevent URL component injection (CWE-99)([`11cdca1`](https://github.com/kondanta/shepherd/commit/11cdca1b51d30d5e48a31eea692a42f0f5ec0125))

- use &Path instead of &PathBuf in write_atomically signature([`8bbfe8f`](https://github.com/kondanta/shepherd/commit/8bbfe8f38190c12a132b699d6c621264bec56f01))

- run blocking filesystem I/O on spawn_blocking threads([`5f95918`](https://github.com/kondanta/shepherd/commit/5f959181f3ec803665dcbf648e686c109596fecf))

- lint issue([`32bfaea`](https://github.com/kondanta/shepherd/commit/32bfaea98062074288d9591965d83bf1d7396b32))

- typo([`e406b62`](https://github.com/kondanta/shepherd/commit/e406b62c17aa603fe6a92a3ed1a97b19b1cd2a2d))


### Code Refactoring

- preserve compose file formatting, dedup auth header, extract write_atomically([`87959d4`](https://github.com/kondanta/shepherd/commit/87959d481c5cc871f296f83fd4ba326dc9e8fa78))

- instrument docker commands ([`01271bb`](https://github.com/kondanta/shepherd/commit/01271bb03c61621adecb5e6cfdc7890d7ff4f35a))

- **tracing:** refactor tracing after config([`d440749`](https://github.com/kondanta/shepherd/commit/d440749f52a0f1bebd32d342134099da7589021f))


### Documentation

- add readme([`72b4326`](https://github.com/kondanta/shepherd/commit/72b4326e98549c9404860f8afd4a31201b2b2c21))


### Features

- automize release cycle (#73)([`0139ed7`](https://github.com/kondanta/shepherd/commit/0139ed74ed71e916aac4e51f5b00a410026e8ac1))

- use axum otel  (#63)([`9abb17d`](https://github.com/kondanta/shepherd/commit/9abb17ddd0cab76e8f6d48642e8dc60895af3e5b))

- use hashset for dedup([`88078de`](https://github.com/kondanta/shepherd/commit/88078de3b1aa03188676c1fa5ef7ee9b1bbcc681))

- compile for arm7([`f463738`](https://github.com/kondanta/shepherd/commit/f463738d75dd88606e866fe1b81a53bbe5cdb02a))

- add service filter (#25)([`e4d51ae`](https://github.com/kondanta/shepherd/commit/e4d51aeebf357d2ddf04714dd7eef7aae99022a8))

- enable custom image for manual deployments([`cbd1854`](https://github.com/kondanta/shepherd/commit/cbd1854cee4760ccea715c5c2fc7b668f0718b39))

- add repo path prefix([`4caa677`](https://github.com/kondanta/shepherd/commit/4caa67714a0ed5d4464174a152093630ae4421ce))

- add polling option([`3989a25`](https://github.com/kondanta/shepherd/commit/3989a25da4801b12fff17b672fcd992322d5005b))

- add docker stuff([`dcfd4e8`](https://github.com/kondanta/shepherd/commit/dcfd4e83a1554bd968ca21e9ae9cea6e4bd18f21))

- add container related commands([`46fb0ab`](https://github.com/kondanta/shepherd/commit/46fb0ab8ca0404326501aadfc4200e455ed990ff)) ⚠ **BREAKING**

- add ci workflow for PRs([`33cd047`](https://github.com/kondanta/shepherd/commit/33cd0477950493f47ca4249eff8b54965e643b4e))

- add justfile([`af34f22`](https://github.com/kondanta/shepherd/commit/af34f22df37263b082cfab74c69c3977ed2e6cb6))

- setup renovate([`7e66f87`](https://github.com/kondanta/shepherd/commit/7e66f879d3edd8e711e109c7856cd143d2136ab2))

- setup server and tracing([`99562ae`](https://github.com/kondanta/shepherd/commit/99562ae92309eb3cd8dc8c78e7f9200a66743a11)) ⚠ **BREAKING**


### Miscellaneous Chores

- **deps:** update lukemathwalker/cargo-chef:latest-rust-alpine docker digest to 38a7576 (#80)([`e9d6443`](https://github.com/kondanta/shepherd/commit/e9d6443434b26433b8ff667e2cd0cf701742d523))

- **deps:** lock file maintenance (#79)([`fca12da`](https://github.com/kondanta/shepherd/commit/fca12da52645f3c9f62ee95f2040e37e457fc142))

- **deps:** update rust crate arc-swap to v1.9.2 (#78)([`49b5def`](https://github.com/kondanta/shepherd/commit/49b5def17cc57d574a84707ce8b7f9ef4af1edf2))

- **deps:** update docker:cli docker digest to 862099a (#72)([`82184dd`](https://github.com/kondanta/shepherd/commit/82184dd9651a7159161bad17163c6cef09910ac2))

- update dependencies (#71)([`6c65cf3`](https://github.com/kondanta/shepherd/commit/6c65cf314dd58d0751b068cca883c7b9b2557171))

- **deps:** update rust crate opentelemetry-semantic-conventions to v0.32.1 (#70)([`a2be0ef`](https://github.com/kondanta/shepherd/commit/a2be0ef1ed00ef21ba0dfd37f5d673627c86b5b9))

- **deps:** lock file maintenance (#65)([`afd4e2e`](https://github.com/kondanta/shepherd/commit/afd4e2e7685385256dc61bbccfecddd156221f14))

- **dependency:** update dependencies (#69)([`6e745c2`](https://github.com/kondanta/shepherd/commit/6e745c2040f6974c4ec0e5e371075f324040b526))

- **deps:** update lukemathwalker/cargo-chef:latest-rust-alpine docker digest to 7447ff7 (#68)([`8d71d60`](https://github.com/kondanta/shepherd/commit/8d71d6067be2cc8373ff2d0b52016d01487850d0))

- **deps:** update docker:cli docker digest to d14410a (#67)([`9933709`](https://github.com/kondanta/shepherd/commit/9933709d50ea80619f6789c3b0b54e414c9df780))

- **deps:** update docker:cli docker digest to 873de13 (#64)([`6038405`](https://github.com/kondanta/shepherd/commit/6038405906a554f86115964b8817731e3e2f0364))

- **deps:** lock file maintenance (#55)([`f0d55af`](https://github.com/kondanta/shepherd/commit/f0d55af767af8d7a0253a91a04eb6a6180d2e806))

- **deps:** update lukemathwalker/cargo-chef:latest-rust-alpine docker digest to c7496a3 (#62)([`4f71c3c`](https://github.com/kondanta/shepherd/commit/4f71c3c080e720ec7700e5d4012ef2069c1cf890))

- **deps:** update docker/dockerfile:1 docker digest to 87999aa (#57)([`f37d765`](https://github.com/kondanta/shepherd/commit/f37d76542e682fa130b4aa08adba27be05e45dd3))

- **deps:** update docker:cli docker digest to 9ba8e32 (#50)([`c279aad`](https://github.com/kondanta/shepherd/commit/c279aad158bea2b3721f97dfe72075967f112161))

- update dependencies (#61)([`b218b4c`](https://github.com/kondanta/shepherd/commit/b218b4c4bc2dd44609f8c23d77326559e12d10b0))

- bump dependencies (#54)([`9311270`](https://github.com/kondanta/shepherd/commit/9311270eafbef00787c25225a5c968dc0c09148c))

- **deps:** update deps (#48)([`28e86c0`](https://github.com/kondanta/shepherd/commit/28e86c044fbf82c24e4080efa9e9ff8f52e49c22))

- update Cargo.lock (#45)([`86f1d97`](https://github.com/kondanta/shepherd/commit/86f1d97ab9293e45d0b9bec25577b03078f0df6c))

- **deps:** update docker:cli docker digest to 17b5c23 (#44)([`62d3500`](https://github.com/kondanta/shepherd/commit/62d3500a1ee10489a3bf11f2007854b7d7888c79))

- update deps([`27d0b2a`](https://github.com/kondanta/shepherd/commit/27d0b2ad78263756e8f1a8058542ce994ee65e41))

- **deps:** update lukemathwalker/cargo-chef:latest-rust-alpine docker digest to b4cf4bd (#43)([`6f1fdb9`](https://github.com/kondanta/shepherd/commit/6f1fdb93b50fc535a89d1aab6eaabac41d0b32af))

- update tokio([`9bb7033`](https://github.com/kondanta/shepherd/commit/9bb7033193447cd557c7371c08c14177dd922f3a))

- bump shepherd version on Cargo.toml([`1208a25`](https://github.com/kondanta/shepherd/commit/1208a250405fb2c5f9aa0db299c0051daa830fe8))

- do not leak full system path([`845dce4`](https://github.com/kondanta/shepherd/commit/845dce4ce014c8a0730bbec7d3479f34adc1215e))

- update deps([`d3320b0`](https://github.com/kondanta/shepherd/commit/d3320b08458c2b4bb61aa228c661cf55f5fce9fe))

- **deps:** update docker:cli docker digest to 2efe7c8 (#41)([`749b9ef`](https://github.com/kondanta/shepherd/commit/749b9ef14ff158083e316e2aec88ff00aa5ecbfb))

- **deps:** update rust crate clap to v4.6.1 (#40)([`1bd9aa0`](https://github.com/kondanta/shepherd/commit/1bd9aa0b2770d48e056bdaae0ac9c8684177427a))

- **deps:** update rust crate tokio to v1.52.0 (#39)([`921f7b2`](https://github.com/kondanta/shepherd/commit/921f7b2f2ce6c305c52520311764d1aedd8c3054))

- **deps:** update rust crate axum to v0.8.9 (#38)([`2f291e9`](https://github.com/kondanta/shepherd/commit/2f291e9538e5d1d355f1769235753f35f3f80376))

- **deps:** update cargo deps([`b820744`](https://github.com/kondanta/shepherd/commit/b820744a876db7d926ca64d927891fe06bbe3f10))

- **deps:** update rust crate tokio to v1.51.1 (#37)([`a5d71df`](https://github.com/kondanta/shepherd/commit/a5d71df7c7a5fb1976e3cffc1ffaae10164f5556))

- **deps:** update docker/dockerfile:1 docker digest to 2780b5c (#35)([`a0f3e9f`](https://github.com/kondanta/shepherd/commit/a0f3e9f3ac0c8f88547225f3a78f7e75fe289824))

- **deps:** update docker:cli docker digest to 0befd75 (#36)([`21496c5`](https://github.com/kondanta/shepherd/commit/21496c51bf9a085c5991e704e0f471ab22ea743f))

- **deps:** update rust crate arc-swap to v1.9.1 (#34)([`ad5aaec`](https://github.com/kondanta/shepherd/commit/ad5aaece82b4d8dfdfdfd3c80d2599cbe209cfaf))

- **deps:** update rust crate tokio to v1.51.0 (#32)([`4fdfde0`](https://github.com/kondanta/shepherd/commit/4fdfde0b80165b07df1b234cda4b9fc8ea5ac022))

- **deps:** update docker:cli docker digest to 18f5ab0 (#33)([`381eb5c`](https://github.com/kondanta/shepherd/commit/381eb5c522009856db101f19e16d9f4f1202b8bc))

- check absolute path for root([`1feee72`](https://github.com/kondanta/shepherd/commit/1feee722664f08999b83afc54da1eaeb6f834e7e))

- **deps:** update hmac and sha2([`4c8f334`](https://github.com/kondanta/shepherd/commit/4c8f3346536f426675b92dbd17e6b792a06292e2))

- update cargo ([`0a30b09`](https://github.com/kondanta/shepherd/commit/0a30b093526c59cdda9d9b3979cdbfc6ead194c7))

- **deps:** update lukemathwalker/cargo-chef:latest-rust-alpine docker digest to 5b2b5c6 (#30)([`c45586b`](https://github.com/kondanta/shepherd/commit/c45586be13bc5cb0f6858b17fc80e4aa20112296))

- **deps:** update docker:cli docker digest to 70303ed (#29)([`84c8c31`](https://github.com/kondanta/shepherd/commit/84c8c3139af05840659e9d2266a0c0696b7a403e))

- **deps:** update rust crate arc-swap to v1.9.0 (#27)([`d4da489`](https://github.com/kondanta/shepherd/commit/d4da489f041b62314c6465d5b5284c5fc5ef0acb))

- **deps:** update rust crate opentelemetry-otlp to v0.31.1 (#26)([`d3aaab9`](https://github.com/kondanta/shepherd/commit/d3aaab9a11f513905cdfca48b7e4fa9449099d4c))

- bump shepherd version([`44c16d6`](https://github.com/kondanta/shepherd/commit/44c16d6097b0d1c809a951d4cd4866d74f86bc29))

- **deps:** update docker/dockerfile:1 docker digest to 4a43a54 (#24)([`28203e5`](https://github.com/kondanta/shepherd/commit/28203e516d445258925a8bab705d39503835bdeb))

- run just fix([`2a09e5d`](https://github.com/kondanta/shepherd/commit/2a09e5d45b8bbac6300e033393d90efab649b43f))

- bump cargo([`c8c2723`](https://github.com/kondanta/shepherd/commit/c8c2723aeba6754a839681682a0b4f9e9036f96e))

- **deps:** pin dependencies (#23)([`12f77b5`](https://github.com/kondanta/shepherd/commit/12f77b52926264cef97fe5570ba97ccffc219d9b))

- update reqwest([`4845327`](https://github.com/kondanta/shepherd/commit/484532786f1d1ec7775df5b1ffa867676cfe2175))

- ignore .env([`6762d72`](https://github.com/kondanta/shepherd/commit/6762d72cdfe60d4e9e346672e4893f4a9851d247))

- update rustfmt([`bc4a40e`](https://github.com/kondanta/shepherd/commit/bc4a40e49de7f579e5c535001c4fc113711b726d))

- update cargo.lock([`75b6817`](https://github.com/kondanta/shepherd/commit/75b681792616ac609b37411d9a50f1c213159031))

- fix fmt([`105c3aa`](https://github.com/kondanta/shepherd/commit/105c3aa0b43530924938aeb9510b788e961e478a))

- update cargo([`85713ee`](https://github.com/kondanta/shepherd/commit/85713eee0f247c5224a3dd63e08a327fb5e89282))

- **deps:** update rust crate clap to v4.5.61 (#18)([`47530af`](https://github.com/kondanta/shepherd/commit/47530affa9ec3a25b97f27f104d0c6def2267866))

- **deps:** update rust crate tempfile to v3.27.0 (#17)([`2032d9e`](https://github.com/kondanta/shepherd/commit/2032d9e31e7e99a9f9687480cc6364971de6c7f3))

- **deps:** update rust crate which to v8.0.2 (#16)([`7f41f2f`](https://github.com/kondanta/shepherd/commit/7f41f2fd493ceae162b10df495e2e6b5ad09cfd5))

- ignore test folder([`d0b3f3c`](https://github.com/kondanta/shepherd/commit/d0b3f3c1917ef97b423739b8272cf9866aa72eb1))

- add endpoint for listing managed services([`d337a38`](https://github.com/kondanta/shepherd/commit/d337a388ece466f710a07f5e2accfa3874a232a5))

- **cargo:** update dependencies([`cd72715`](https://github.com/kondanta/shepherd/commit/cd72715bf118b86cec566ac7e0c0508422813d93))

- **deps:** update rust crate tokio to v1.50.0 (#15)([`4e23cb6`](https://github.com/kondanta/shepherd/commit/4e23cb6d168462b5aea955d9e806c06aa79cc03a))

- **deps:** update rust crate tokio-macros to v2.6.1 (#14)([`9f1bc4d`](https://github.com/kondanta/shepherd/commit/9f1bc4d8720363e468e719456a21e9b497d34860))

- **deps:** update rust crate tempfile to v3.26.0 (#13)([`621ea7f`](https://github.com/kondanta/shepherd/commit/621ea7f882389db4345c2d4d5d69f905d6e0b6d9))

- **deps:** update rust crate clap to v4.5.60 (#12)([`25b4149`](https://github.com/kondanta/shepherd/commit/25b4149ecc20b098e3621ed358520f6a1ac9b7cb))

- **deps:** update rust crate arc-swap to v1.8.2 (#11)([`7153917`](https://github.com/kondanta/shepherd/commit/71539170397a89d69a81451399d0cef49107f90b))

- **deps:** update rust crate env_logger to v0.11.9 (#10)([`e0f0c0b`](https://github.com/kondanta/shepherd/commit/e0f0c0b70b7c67b3a436fd7a514b4a765babe7ac))

- **deps:** update rust crate clap to v4.5.58 (#9)([`59c720b`](https://github.com/kondanta/shepherd/commit/59c720bc9ef060e81f186d574ff0e49fb0def4bc))

- **deps:** update rust crate tempfile to v3.25.0 (#8)([`9152f61`](https://github.com/kondanta/shepherd/commit/9152f61e0cb1210b6ec11526d9e30a6477db8ced))

- **deps:** update rust crate clap to v4.5.57 (#2)([`23bfd10`](https://github.com/kondanta/shepherd/commit/23bfd1053041ddb33b003bc797d75ffa8ff8cf14))

- **deps:** update rust crate arc-swap to v1.8.1 (#7)([`e280881`](https://github.com/kondanta/shepherd/commit/e2808813992365115cb1a55be01f2375108f9543))

- **env:** add .env ([`08003e2`](https://github.com/kondanta/shepherd/commit/08003e2b2f04133c0cb89be449e82b923e1f8b18))

- **cargo:** update cargo.lock([`2953baf`](https://github.com/kondanta/shepherd/commit/2953bafc42989deb374f3ecc37df7d2086302758))

- **deps:** pin rust crate tempfile to =3.24.0 (#4)([`91a5ca4`](https://github.com/kondanta/shepherd/commit/91a5ca4507ecd60cb9c389ae3ed716af021a8bd4))

- add/remove dependencies([`e90a3bd`](https://github.com/kondanta/shepherd/commit/e90a3bdac2f4fb1ebfcab6b7e231ab561e53cb41))

- **clap:** bump version([`50843b5`](https://github.com/kondanta/shepherd/commit/50843b54f0a03e5ac37c2ff5bc857248e7f42254))

- bump clap([`341b87a`](https://github.com/kondanta/shepherd/commit/341b87a93508a67e9b21df0961b226238197f0fc))

- init project properly([`918f723`](https://github.com/kondanta/shepherd/commit/918f723da69d458a0559b768ee2a0a8a5c047323))



