-- explore-e2e: database thứ hai cho robotics-backend, cùng instance timescale với platform.
CREATE ROLE rbe LOGIN PASSWORD 'e2e-mat-khau';
CREATE DATABASE rbe OWNER rbe;
