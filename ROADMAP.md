## todo

### v0.5.0
- [x] tooling
    - [x] .d.json documentation file automation
- [ ] standard library
    - [x] host
        - [x] application builder
        - [x] application
            - [x] logging
            - [ ] graphics
                - [x] image output
                - [xz] shapes
                    - [x] rect
                    - [x] circle
                    - [x] line
                - [x] images
                - [x] text
                - [x] clipping
            - [ ] window handling
                - [ ] window events
                - [ ] graphics output
    - [ ] serde rework
        - [x] CSV
        - [x] XML
        - [x] compression
            - [x] flate
            - [x] zlib
            - [x] gzip
            - [x] zstd
    - [ ] cryptography
        - [x] hash
            - [x] sha256
            - [x] blake3
            - [x] Keccak-256
            - [x] HMAC secrets
        - [x] cipher
            - [x] AES-256-GCM
            - [x] ChaCha20-Poly1305
        - [x] random
            - [x] secure random bytes
        - [x] passwords
            - [x] hashing
            - [x] verification
- [ ] configuration
    - [ ] build folder

### v0.6.0
- [ ] standard library
    - [ ] networking
        - [ ] TLS
        - [ ] websockets
        - [ ] UDP
    - [ ] cryptography
        - [ ] key derivation
            - [ ] HKDF
        - [ ] post quantum
            - [ ] ML-KEM
            - [ ] ML-DSA
    - [ ] secrets (os credentials storage)
    - [ ] Authentication
        - [ ] OAuth


### do at a later veresion
- [ ] standard library
    - [ ] system
        - [ ] gpu
            - [ ] gpu picking
            - [ ] compute shaders
    - [ ] media
        - [ ] spectrum
            - [ ] FFT
            - [ ] convolution
            - [ ] time stretch
            - [ ] pitch shifting(phase vocoder)
            - [ ] formants
            - [ ] LPC
            - [ ] spectral envelope