-- Optional seed data. Run with:
--   sqlcmd -S localhost,14333 -U sa -P DemoPass123! -i seed.sql
USE freight;
INSERT INTO dbo.shipments (reference, origin, destination, status) VALUES
('SHP-1001', 'Dhaka', 'Rotterdam', 'in_transit'),
('SHP-1002', 'Chattogram', 'Singapore', 'created'),
('SHP-1003', 'Shanghai', 'Hamburg', 'delivered'),
('SHP-1004', 'Mumbai', 'Felixstowe', 'delayed'),
('SHP-1005', 'Busan', 'Los Angeles', 'in_transit');
