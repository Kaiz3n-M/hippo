"""Small amount of spherical astronomy, good to a few arc minutes."""

import math
from datetime import datetime, timedelta, timezone

J2000 = datetime(2000, 1, 1, 12, 0, tzinfo=timezone.utc)
SIDEREAL_RATE = 1.00273790935


def sidereal_hours(when, lon_deg):
    """Local mean sidereal time in hours for an aware UTC datetime."""
    days = (when - J2000).total_seconds() / 86400.0
    gmst = 18.697374558 + 24.06570982441908 * days
    return (gmst + lon_deg / 15.0) % 24.0


def hour_angle(ra_h, when, lon_deg):
    """Hour angle in hours, -12 to 12. Positive means west of the meridian."""
    angle = (sidereal_hours(when, lon_deg) - ra_h) % 24.0
    return angle - 24.0 if angle > 12.0 else angle


def alt_az(ra_h, dec_deg, when, lat_deg, lon_deg):
    """Return (altitude, azimuth) in degrees, azimuth from north through east."""
    ha = math.radians(hour_angle(ra_h, when, lon_deg) * 15.0)
    dec = math.radians(dec_deg)
    lat = math.radians(lat_deg)
    sin_alt = (math.sin(dec) * math.sin(lat)
               + math.cos(dec) * math.cos(lat) * math.cos(ha))
    alt = math.asin(max(-1.0, min(1.0, sin_alt)))
    y = -math.cos(dec) * math.sin(ha)
    x = math.sin(dec) * math.cos(lat) - math.cos(dec) * math.sin(lat) * math.cos(ha)
    az = math.degrees(math.atan2(y, x)) % 360.0
    return math.degrees(alt), az


def transit_utc(ra_h, lon_deg, after):
    """First time at or after `after` when the object crosses the meridian."""
    wait = (ra_h - sidereal_hours(after, lon_deg)) % 24.0
    return after + timedelta(hours=wait / SIDEREAL_RATE)


def separation(ra1_h, dec1_deg, ra2_h, dec2_deg):
    """Angular distance in degrees between two positions."""
    d1 = math.radians(dec1_deg)
    d2 = math.radians(dec2_deg)
    dra = math.radians((ra1_h - ra2_h) * 15.0)
    cos_sep = (math.sin(d1) * math.sin(d2)
               + math.cos(d1) * math.cos(d2) * math.cos(dra))
    return math.degrees(math.acos(max(-1.0, min(1.0, cos_sep))))
