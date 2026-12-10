#if os(macOS)
import AppKit
#else
import UIKit
#endif
import Foundation
import QuartzCore

public typealias CAQuartzDisplayLinkCallback = @convention(c) (UnsafeMutableRawPointer?, Double, Double) -> Void

@available(macOS 14.0, *)
@objc final class CAQuartzDisplayLinkTarget: NSObject {
    let callback: CAQuartzDisplayLinkCallback?
    let context: UnsafeMutableRawPointer?

    init(callback: CAQuartzDisplayLinkCallback?, context: UnsafeMutableRawPointer?) {
        self.callback = callback
        self.context = context
    }

    @objc func tick(_ sender: CADisplayLink) {
        callback?(context, sender.timestamp, sender.targetTimestamp)
    }
}

@available(macOS 14.0, *)
final class CAQuartzDisplayLinkBox {
    let target: CAQuartzDisplayLinkTarget
    let link: CADisplayLink

    init(target: CAQuartzDisplayLinkTarget, link: CADisplayLink) {
        self.target = target
        self.link = link
    }
}

@available(macOS 14.0, *)
private func caBorrowQuartzDisplayLinkBox(_ handle: UnsafeMutableRawPointer?) -> CAQuartzDisplayLinkBox? {
    guard let handle else { return nil }
    return Unmanaged<CAQuartzDisplayLinkBox>.fromOpaque(handle).takeUnretainedValue()
}

@available(macOS 14.0, *)
private func caMakeQuartzDisplayLink(
    _ callback: CAQuartzDisplayLinkCallback?,
    _ context: UnsafeMutableRawPointer?
) -> UnsafeMutableRawPointer? {
    guard Thread.isMainThread else { return nil }
    let target = CAQuartzDisplayLinkTarget(callback: callback, context: context)
    let selector = #selector(CAQuartzDisplayLinkTarget.tick(_:))
    #if os(macOS)
    guard let screen = NSScreen.screens.first ?? NSScreen.main else { return nil }
    let link = screen.displayLink(target: target, selector: selector)
    #else
    let link = CADisplayLink(target: target, selector: selector)
    #endif
    return caRetain(CAQuartzDisplayLinkBox(target: target, link: link))
}

@_cdecl("ca_quartz_display_link_new_main_screen")
public func ca_quartz_display_link_new_main_screen() -> UnsafeMutableRawPointer? {
    guard #available(macOS 14.0, *) else { return nil }
    return caMakeQuartzDisplayLink(nil, nil)
}

@_cdecl("ca_quartz_display_link_new_main_screen_with_callback")
public func ca_quartz_display_link_new_main_screen_with_callback(
    _ callback: CAQuartzDisplayLinkCallback?,
    _ context: UnsafeMutableRawPointer?
) -> UnsafeMutableRawPointer? {
    guard #available(macOS 14.0, *) else { return nil }
    return caMakeQuartzDisplayLink(callback, context)
}

@_cdecl("ca_quartz_display_link_add_to_main_run_loop")
public func ca_quartz_display_link_add_to_main_run_loop(_ handle: UnsafeMutableRawPointer?) {
    guard #available(macOS 14.0, *), Thread.isMainThread, let box = caBorrowQuartzDisplayLinkBox(handle) else { return }
    box.link.add(to: .main, forMode: .common)
}

@_cdecl("ca_quartz_display_link_remove_from_main_run_loop")
public func ca_quartz_display_link_remove_from_main_run_loop(_ handle: UnsafeMutableRawPointer?) {
    guard #available(macOS 14.0, *), Thread.isMainThread, let box = caBorrowQuartzDisplayLinkBox(handle) else { return }
    box.link.remove(from: .main, forMode: .common)
}

@_cdecl("ca_quartz_display_link_invalidate")
public func ca_quartz_display_link_invalidate(_ handle: UnsafeMutableRawPointer?) {
    guard #available(macOS 14.0, *), let box = caBorrowQuartzDisplayLinkBox(handle) else { return }
    box.link.invalidate()
}

@_cdecl("ca_quartz_display_link_is_paused")
public func ca_quartz_display_link_is_paused(_ handle: UnsafeMutableRawPointer?) -> Bool {
    guard #available(macOS 14.0, *), let box = caBorrowQuartzDisplayLinkBox(handle) else { return false }
    return box.link.isPaused
}

@_cdecl("ca_quartz_display_link_set_paused")
public func ca_quartz_display_link_set_paused(_ handle: UnsafeMutableRawPointer?, _ paused: Bool) {
    guard #available(macOS 14.0, *), let box = caBorrowQuartzDisplayLinkBox(handle) else { return }
    box.link.isPaused = paused
}

@_cdecl("ca_quartz_display_link_set_preferred_frame_rate_range")
public func ca_quartz_display_link_set_preferred_frame_rate_range(
    _ handle: UnsafeMutableRawPointer?,
    _ minimum: Float,
    _ maximum: Float,
    _ preferred: Float
) {
    guard #available(macOS 14.0, *), let box = caBorrowQuartzDisplayLinkBox(handle) else { return }
    box.link.preferredFrameRateRange = CAFrameRateRange(minimum: minimum, maximum: maximum, preferred: preferred)
}

@_cdecl("ca_quartz_display_link_get_timestamp")
public func ca_quartz_display_link_get_timestamp(_ handle: UnsafeMutableRawPointer?) -> Double {
    guard #available(macOS 14.0, *), let box = caBorrowQuartzDisplayLinkBox(handle) else { return 0 }
    return box.link.timestamp
}

@_cdecl("ca_quartz_display_link_get_duration")
public func ca_quartz_display_link_get_duration(_ handle: UnsafeMutableRawPointer?) -> Double {
    guard #available(macOS 14.0, *), let box = caBorrowQuartzDisplayLinkBox(handle) else { return 0 }
    return box.link.duration
}

@_cdecl("ca_quartz_display_link_get_target_timestamp")
public func ca_quartz_display_link_get_target_timestamp(_ handle: UnsafeMutableRawPointer?) -> Double {
    guard #available(macOS 14.0, *), let box = caBorrowQuartzDisplayLinkBox(handle) else { return 0 }
    return box.link.targetTimestamp
}
