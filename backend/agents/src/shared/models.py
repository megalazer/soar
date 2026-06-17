from pydantic import BaseModel, Field
from typing import Optional, List

class Airport(BaseModel):
    code: str
    name: str
    city: str
    country: str

class FlightSegment(BaseModel):
    id: str
    flight_number: str
    operating_carrier: str
    departure_airport: Airport
    arrival_airport: Airport
    departure_time: str # ISO 8601
    arrival_time: str   # ISO 8601
    duration: str
    cabin_class: str

class FlightOption(BaseModel):
    id: str
    segments: List[FlightSegment]
    price_cents: int
    currency: str
    miles_cost: Optional[int] = None
    booking_path: str # "airline_direct" | "gds"
    status_benefits: List[str] = Field(default_factory=list)

class Passenger(BaseModel):
    first_name: str
    last_name: str
    date_of_birth: str
    gender: str
    passport_number: Optional[str] = None
    passport_expiry: Optional[str] = None
    passport_nationality: Optional[str] = None
    ktn: Optional[str] = None

class AirlineCredential(BaseModel):
    airline: str # "aa", "ua", "dl", "wn"
    username: str
    password: str # Decrypted password
    cookie_jar: Optional[bytes] = None
