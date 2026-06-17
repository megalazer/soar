import asyncio
from typing import List
from playwright.async_api import async_playwright
import structlog

from src.shared.models import FlightOption, Airport, FlightSegment, AirlineCredential

logger = structlog.get_logger()

class SearchAgent:
    """
    SearchAgent navigates airline websites using Playwright with the user's
    saved cookies/credentials to query live flights, fares, and miles options.
    """
    
    def __init__(self, user_id: str, credentials: List[AirlineCredential]):
        self.user_id = user_id
        self.credentials = credentials

    async def search_all(
        self, 
        origin: str, 
        destination: str, 
        departure_date: str, 
        cabin_class: str
    ) -> List[FlightOption]:
        
        tasks = []
        for cred in self.credentials:
            tasks.append(
                self.search_airline(cred, origin, destination, departure_date, cabin_class)
            )
            
        # Parallel search across airlines
        results = await asyncio.gather(*tasks, return_exceptions=True)
        
        flat_results = []
        for res in results:
            if isinstance(res, list):
                flat_results.extend(res)
            elif isinstance(res, Exception):
                logger.error("Airline search failed with exception", error=str(res))
                
        return flat_results

    async def search_airline(
        self,
        credential: AirlineCredential,
        origin: str,
        destination: str,
        departure_date: str,
        cabin_class: str
    ) -> List[FlightOption]:
        
        logger.info("Starting browser search for airline", airline=credential.airline, user_id=self.user_id)
        
        # Open Playwright browser
        async with async_playwright() as p:
            browser = await p.chromium.launch(
                headless=True,
                args=["--disable-blink-features=AutomationControlled"]
            )
            
            # Setup context with cookies if available to skip login
            context = await browser.new_context()
            
            if credential.cookie_jar:
                # In a real app, decrypt and load cookies into context
                pass
                
            page = await context.new_page()
            
            # Navigate to airline booking/search flow
            if credential.airline == "ua":
                await page.goto("https://www.united.com")
                # Navigate search UI, submit dates and airports...
                # Since we are mock testing locally, we simulate results
                await asyncio.sleep(2)
                
            elif credential.airline == "aa":
                await page.goto("https://www.aa.com")
                await asyncio.sleep(2)

            await browser.close()
            
            # Return mocked flight options representing scraped results
            return self._mock_scraped_results(credential.airline, origin, destination, departure_date, cabin_class)

    def _mock_scraped_results(
        self, 
        airline: str, 
        origin: str, 
        destination: str, 
        departure_date: str, 
        cabin_class: str
    ) -> List[FlightOption]:
        
        segment = FlightSegment(
            id=f"{airline.upper()}-123",
            flight_number=f"{airline.upper()}123",
            operating_carrier=airline.upper(),
            departure_airport=Airport(code=origin, name="Origin Airport", city="Origin City", country="US"),
            arrival_airport=Airport(code=destination, name="Destination Airport", city="Destination City", country="US"),
            departure_time=f"{departure_date}T08:00:00Z",
            arrival_time=f"{departure_date}T11:00:00Z",
            duration="PT3H",
            cabin_class=cabin_class
        )
        
        return [
            FlightOption(
                id=f"{airline}-scraped-{origin}-{destination}",
                segments=[segment],
                price_cents=18000, # $180.00
                currency="USD",
                miles_cost=12500, # 12.5k miles
                booking_path="airline_direct",
                status_benefits=["free_checked_bag", "priority_boarding"]
            )
        ]
