import {
    BedDouble,
    Car,
    Coins,
    Cookie,
    Droplet,
    Dumbbell,
    Ellipsis,
    Flame,
    Fuel,
    HeartPulse,
    Gift,
    House,
    Lamp,
    Landmark,
    Luggage,
    Package,
    Palette,
    ParkingMeter,
    PartyPopper,
    Pill,
    Plane,
    Plug,
    Receipt,
    Repeat,
    Route,
    Shield,
    ShieldCheck,
    ShoppingBasket,
    Sofa,
    Sparkles,
    SprayCan,
    Stethoscope,
    Ticket,
    TrainFront,
    Trash,
    Tv,
    UtensilsCrossed,
    Wifi,
    Wine,
    Wrench,
    Zap,
} from 'lucide-react';
import type { LucideIcon } from 'lucide-react';

/**
 * Icons per category key (`group.category`). The keys come from the server
 * (`Category` in src/models/expense.rs). Each group's "other" has its own icon, so they can be told
 * apart; a key without an icon (`general.other`) gets the generic one.
 */
const icons: Record<string, LucideIcon> = {
    'utilities.water': Droplet,
    'utilities.electricity': Zap,
    'utilities.heating': Flame,
    'utilities.internet': Wifi,
    'utilities.cleaning': SprayCan,
    'utilities.serafe': Tv,
    'utilities.waste': Trash,
    'utilities.subscriptions': Repeat,
    'utilities.other': Plug,
    'home.rent': House,
    'home.mortgage_interest': Landmark,
    'home.maintenance': Wrench,
    'home.supplies': Package,
    'home.furniture': Sofa,
    'home.contents_insurance': ShieldCheck,
    'home.other': Lamp,
    'transport.car': Car,
    'transport.fuel': Fuel,
    'transport.parking': ParkingMeter,
    'transport.public': TrainFront,
    'transport.other': Route,
    'holidays.hotel': BedDouble,
    'holidays.flights': Plane,
    'holidays.activities': Ticket,
    'holidays.other': Luggage,
    'food.groceries': ShoppingBasket,
    'food.restaurants': UtensilsCrossed,
    'food.drinks': Wine,
    'food.other': Cookie,
    'leisure.going_out': PartyPopper,
    'leisure.sport': Dumbbell,
    'leisure.hobbies': Palette,
    'leisure.other': Sparkles,
    'health.pharmacy': Pill,
    'health.doctor': Stethoscope,
    'health.other': HeartPulse,
    'finance.taxes': Receipt,
    'finance.insurance': Shield,
    'finance.other': Coins,
    'general.gifts': Gift,
};

export function categoryIcon(key: string | null): LucideIcon {
    return (key && icons[key]) || Ellipsis;
}

/** Whether the key is a group's catch-all ("other"), which needs the group name to be recognizable. */
export function isOther(key: string): boolean {
    return key.endsWith('.other') && key !== 'general.other';
}

export function categoryGroup(key: string): string {
    return key.split('.')[0];
}

/** The keys grouped for a `<select>` with `<optgroup>`s, in the server's order. */
export function groupCategories(keys: string[]): [string, string[]][] {
    const groups = new Map<string, string[]>();
    for (const key of keys) {
        const group = categoryGroup(key);
        groups.set(group, [...(groups.get(group) ?? []), key]);
    }
    return [...groups];
}
