import SwiftUI

@main
struct SoarApp: App {
    @StateObject private var storeManager = StoreManager.shared
    @StateObject private var apiClient = APIClient.shared

    init() {
        // Configure RevenueCat on launch
        // Purchases.configure(withAPIKey: "rc_api_key_placeholder")
    }

    var body: some Scene {
        WindowGroup {
            MainTabView()
                .environmentObject(storeManager)
                .environmentObject(apiClient)
        }
    }
}

struct MainTabView: View {
    @State private var selectedTab = 0

    var body: some View {
        TabView(selection: $selectedTab) {
            SearchView()
                .tabItem {
                    Label("Search", systemImage: "airplane.departure")
                }
                .tag(0)

            TripsView()
                .tabItem {
                    Label("Trips", systemImage: "ticket")
                }
                .tag(1)

            ProfileView()
                .tabItem {
                    Label("Profile", systemImage: "person.crop.circle")
                }
                .tag(2)
        }
        .tint(.blue)
    }
}
