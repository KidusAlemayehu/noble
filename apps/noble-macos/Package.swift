// swift-tools-version: 5.9
import Foundation
import PackageDescription

let packageDir = URL(fileURLWithPath: #filePath).deletingLastPathComponent().path
let ffiLibDir = ProcessInfo.processInfo.environment["NOBLE_FFI_LIB_DIR"]
    ?? "\(packageDir)/Native/lib"

let package = Package(
    name: "NobleMacOS",
    platforms: [
        .macOS(.v13),
    ],
    products: [
        .executable(name: "Noble", targets: ["Noble"]),
        .library(name: "NobleAppCore", targets: ["NobleAppCore"]),
    ],
    targets: [
        .systemLibrary(
            name: "CNobleFFI",
            path: "Native/include"
        ),
        .target(
            name: "NobleAppCore",
            dependencies: ["CNobleFFI"],
            path: "Noble",
            exclude: [
                "App",
                "Resources",
            ],
            linkerSettings: [
                .unsafeFlags(["-L\(ffiLibDir)"]),
                .linkedLibrary("noble_ffi"),
            ]
        ),
        .executableTarget(
            name: "Noble",
            dependencies: ["NobleAppCore"],
            path: "Noble/App",
            linkerSettings: [
                .unsafeFlags(["-L\(ffiLibDir)"]),
                .linkedLibrary("noble_ffi"),
            ]
        ),
        .testTarget(
            name: "NobleTests",
            dependencies: ["NobleAppCore", "CNobleFFI"],
            path: "Tests/NobleTests",
            linkerSettings: [
                .unsafeFlags(["-L\(ffiLibDir)"]),
                .linkedLibrary("noble_ffi"),
            ]
        ),
    ]
)
