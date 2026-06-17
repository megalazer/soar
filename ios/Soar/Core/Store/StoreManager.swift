import Foundation
import SwiftUI

class StoreManager: ObservableObject {
    static let shared = StoreManager()

    @Published var isProActive: Bool = false
    @Published var milesBookingEnabled: Bool = false
    @Published var autoCheckInEnabled: Bool = false
    
    init() {
        // Fetch active subscriber entitlements from RevenueCat
        refreshEntitlements()
    }

    func refreshEntitlements() {
        // Mocking RevenueCat entitlement status
        // In production:
        // Purchases.shared.getCustomerInfo { (customerInfo, error) in
        //     self.isProActive = customerInfo?.entitlements["pro"]?.isActive == true
        // }
        
        // Let's enable Pro by default locally for dev testing
        self.isProActive = true
        self.milesBookingEnabled = true
        self.autoCheckInEnabled = true
    }

    func purchasePro() async -> Bool {
        // Trigger RevenueCat purchase flow
        // In production:
        // do {
        //     let result = try await Purchases.shared.purchase(package: proPackage)
        //     return result.customerInfo.entitlements["pro"]?.isActive == true
        // } catch { ... }
        
        return true
    }
}
