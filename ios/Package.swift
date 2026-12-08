// swift-tools-version: 5.10
// FAS-09 — Paquete SwiftUI multiplataforma (iOS 16+ / macOS 13+ para tests rápidos en host).
import PackageDescription

let package = Package(
    name: "MIPVentaXKit",
    defaultLocalization: "es-CU",
    platforms: [
        .iOS(.v16),
        .macOS(.v13)
    ],
    products: [
        .library(
            name: "MIPVentaXKit",
            targets: ["MIPVentaXKit"]
        )
    ],
    targets: [
        .target(
            name: "MIPVentaXKit",
            path: "Sources/MIPVentaXKit",
            resources: [
                .process("Resources")
            ]
        ),
        .testTarget(
            name: "MIPVentaXKitTests",
            dependencies: ["MIPVentaXKit"],
            path: "Tests/MIPVentaXKitTests"
        )
    ]
)
